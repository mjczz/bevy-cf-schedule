use chrono::{Datelike, Duration, NaiveDate};
use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Wod,
    Strength,
    Gymnastics,
    Endurance,
    Basics,
}

impl Kind {
    pub const ALL: [Self; 5] = [
        Self::Wod,
        Self::Strength,
        Self::Gymnastics,
        Self::Endurance,
        Self::Basics,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Wod => "综合训练",
            Self::Strength => "力量举重",
            Self::Gymnastics => "体操技巧",
            Self::Endurance => "心肺耐力",
            Self::Basics => "基础入门",
        }
    }
}

pub fn monday(date: NaiveDate) -> NaiveDate {
    date - Duration::days(date.weekday().num_days_from_monday().into())
}

pub fn time(minutes: u16) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

pub type Id = u64;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Gym {
    pub id: Id,
    pub name: String,
    pub address: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Coach {
    pub id: Id,
    pub gym: Id,
    pub name: String,
    pub specialty: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Course {
    pub id: Id,
    pub gym: Id,
    pub name: String,
    pub kind: Kind,
    pub duration: u16,
    pub description: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Driving {
    pub subject: String,
    pub location: String,
    pub instructor: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Activity {
    Workout { coach: Id, course: Id },
    Lesson { driving: Driving },
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Plan {
    pub id: Id,
    // Preserve the existing top-level coach/course keys in saved workout plans.
    #[serde(flatten)]
    pub activity: Activity,
    pub date: NaiveDate,
    pub start: u16,
    pub duration: u16,
    pub notes: String,
    pub record: Option<Record>,
}

impl Plan {
    pub fn driving(&self) -> bool {
        matches!(self.activity, Activity::Lesson { .. })
    }

    pub fn title<'a>(&'a self, data: &'a Schedule) -> &'a str {
        match &self.activity {
            Activity::Workout { course, .. } => &data.course(*course).name,
            Activity::Lesson { driving } => &driving.subject,
        }
    }

    pub fn details(&self, data: &Schedule) -> String {
        match &self.activity {
            Activity::Workout { course, coach } => format!(
                "{}  ·  {}",
                data.gym(data.course(*course).gym).name,
                data.coach(*coach).name
            ),
            Activity::Lesson { driving } => {
                ["学车", driving.location.trim(), driving.instructor.trim()]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join("  ·  ")
            }
        }
    }

    pub fn summary(&self, data: &Schedule) -> String {
        format!(
            "{}  {} – {}    {}",
            self.date,
            time(self.start),
            time(self.start + self.duration),
            self.title(data)
        )
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Record {
    pub minutes: u16,
    pub result: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Schedule {
    pub gyms: Vec<Gym>,
    pub coaches: Vec<Coach>,
    pub courses: Vec<Course>,
    pub plans: Vec<Plan>,
}

pub struct MonthChart<'a> {
    pub minutes: Vec<u32>,
    pub sessions: Vec<Vec<(&'a Plan, &'a Record)>>,
}

pub enum Item {
    Gym(Gym),
    Coach(Coach),
    Course(Course),
    Plan(Plan),
}

impl Item {
    pub fn id(&self) -> Id {
        match self {
            Self::Gym(g) => g.id,
            Self::Coach(c) => c.id,
            Self::Course(c) => c.id,
            Self::Plan(p) => p.id,
        }
    }

    pub fn summary(&self, data: &Schedule) -> String {
        match self {
            Self::Gym(g) => g.name.clone(),
            Self::Coach(c) => format!("{} · {}", data.gym(c.gym).name, c.name),
            Self::Course(c) => format!("{} · {}", data.gym(c.gym).name, c.name),
            Self::Plan(p) => p.summary(data),
        }
    }

    pub fn references(&self, data: &Schedule) -> Option<String> {
        match self {
            Self::Gym(g) => {
                let coaches = data.coaches.iter().filter(|c| c.gym == g.id).count();
                let courses = data.courses.iter().filter(|c| c.gym == g.id).count();
                (coaches + courses > 0).then(|| format!("关联 {coaches} 位教练、{courses} 门课程"))
            }
            Self::Coach(_) | Self::Course(_) => {
                let count = data
                    .plans
                    .iter()
                    .filter(|p| match (self, &p.activity) {
                        (Self::Coach(c), Activity::Workout { coach, .. }) => c.id == *coach,
                        (Self::Course(c), Activity::Workout { course, .. }) => c.id == *course,
                        _ => false,
                    })
                    .count();
                (count > 0).then(|| format!("关联 {count} 项计划"))
            }
            Self::Plan(_) => None,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Gym(_) => "场馆",
            Self::Coach(_) => "教练",
            Self::Course(_) => "课程",
            Self::Plan(p) if p.driving() => "学车计划",
            Self::Plan(_) => "训练计划",
        }
    }
}

pub fn month(date: NaiveDate) -> NaiveDate {
    date.with_day(1).unwrap()
}

impl Schedule {
    pub fn gym(&self, id: Id) -> &Gym {
        self.gyms.iter().find(|g| g.id == id).unwrap()
    }
    pub fn coach(&self, id: Id) -> &Coach {
        self.coaches.iter().find(|c| c.id == id).unwrap()
    }
    pub fn course(&self, id: Id) -> &Course {
        self.courses.iter().find(|c| c.id == id).unwrap()
    }
    pub fn plan(&self, id: Id) -> &Plan {
        self.plans.iter().find(|p| p.id == id).unwrap()
    }

    pub fn in_month(&self, date: NaiveDate) -> impl Iterator<Item = &Plan> {
        self.plans
            .iter()
            .filter(move |p| month(p.date) == month(date))
    }

    pub fn month_chart(
        &self,
        date: NaiveDate,
        driving: bool,
        subject: Option<&str>,
    ) -> MonthChart<'_> {
        let first = month(date);
        let days = (first + chrono::Months::new(1) - first).num_days() as usize;
        let mut sessions = vec![Vec::new(); days];
        for plan in self.in_month(date) {
            if plan.driving() != driving
                || (driving && subject.is_some_and(|s| plan.title(self).trim() != s))
            {
                continue;
            }
            if let Some(record) = &plan.record {
                sessions[plan.date.day0() as usize].push((plan, record));
            }
        }
        let minutes = sessions
            .iter()
            .map(|day| day.iter().map(|(_, r)| u32::from(r.minutes)).sum())
            .collect();
        MonthChart { minutes, sessions }
    }

    pub fn available_gym(&self) -> Option<Id> {
        self.gyms
            .iter()
            .find(|g| {
                self.coaches.iter().any(|c| c.gym == g.id)
                    && self.courses.iter().any(|c| c.gym == g.id)
            })
            .map(|g| g.id)
    }

    // IDs stay stable across renames, sorting and JSON round trips.
    pub fn delete_many(&self, items: &[Item]) -> Result<Self, String> {
        let first = items.first().ok_or("请先勾选要删除的条目")?;
        let ids: std::collections::HashSet<_> = items.iter().map(Item::id).collect();
        if ids.len() != items.len()
            || items
                .iter()
                .any(|item| std::mem::discriminant(item) != std::mem::discriminant(first))
        {
            return Err("请选择同一列表的不同条目".into());
        }
        let mut next = self.clone();
        macro_rules! remove {
            ($list:expr) => {{
                let before = $list.len();
                $list.retain(|entry| !ids.contains(&entry.id));
                if before - $list.len() != ids.len() {
                    return Err("部分条目已不存在，请重新选择".into());
                }
            }};
        }
        match first {
            Item::Gym(_) => remove!(next.gyms),
            Item::Coach(_) => remove!(next.coaches),
            Item::Course(_) => remove!(next.courses),
            Item::Plan(_) => remove!(next.plans),
        }
        next.validate()?;
        Ok(next)
    }

    pub fn changed(&self, item: &Item, delete: bool, today: NaiveDate) -> Result<Self, String> {
        if delete {
            return self.delete_many(std::slice::from_ref(item));
        }
        let mut next = self.clone();
        macro_rules! update {
            ($list:expr,$entry:expr) => {{
                if $entry.id == 0 {
                    let mut value = $entry.clone();
                    value.id = $list.iter().map(|v| v.id).max().unwrap_or(0) + 1;
                    $list.push(value);
                } else {
                    *$list
                        .iter_mut()
                        .find(|v| v.id == $entry.id)
                        .ok_or("找不到该条目")? = $entry.clone();
                }
            }};
        }
        match item {
            Item::Gym(g) => update!(next.gyms, g),
            Item::Coach(c) => update!(next.coaches, c),
            Item::Course(c) => update!(next.courses, c),
            Item::Plan(p) => {
                if p.record.is_some() && p.date > today {
                    return Err("只能登记今天或之前的记录".into());
                }
                update!(next.plans, p);
            }
        }
        next.validate()?;
        Ok(next)
    }

    fn validate(&mut self) -> Result<(), String> {
        fn names<'a>(items: impl Iterator<Item = (Id, Id, &'a str)>) -> Result<(), String> {
            let mut seen = std::collections::HashSet::new();
            let mut ids = std::collections::HashSet::new();
            for (id, gym, name) in items {
                if id == 0 || id == Id::MAX || !ids.insert(id) {
                    return Err("数据编号重复或无效".into());
                }
                if name.trim().is_empty() {
                    return Err("请填写名称".into());
                }
                if !seen.insert((gym, name.trim().to_lowercase())) {
                    return Err(format!("“{name}”已存在，请使用其他名称"));
                }
            }
            Ok(())
        }
        names(self.gyms.iter().map(|g| (g.id, 0, g.name.as_str())))?;
        names(self.coaches.iter().map(|c| (c.id, c.gym, c.name.as_str())))?;
        names(self.courses.iter().map(|c| (c.id, c.gym, c.name.as_str())))?;
        for gym in self
            .coaches
            .iter()
            .map(|c| c.gym)
            .chain(self.courses.iter().map(|c| c.gym))
        {
            if !self.gyms.iter().any(|g| g.id == gym) {
                return Err("请先选择场馆。删除场馆前需先移除关联的教练和课程".into());
            }
        }
        if self
            .courses
            .iter()
            .any(|c| !(1..=1440).contains(&c.duration))
        {
            return Err("课程时长需为 1 到 1440 分钟".into());
        }
        self.plans.sort_by_key(|p| (p.date, p.start));
        let mut ids = std::collections::HashSet::new();
        let mut previous: Option<&Plan> = None;
        for p in &self.plans {
            if p.id == 0 || p.id == Id::MAX || !ids.insert(p.id) {
                return Err("训练计划编号无效".into());
            }
            match &p.activity {
                Activity::Workout { coach, course } => {
                    let coach = self.coaches.iter().find(|c| c.id == *coach);
                    let course = self.courses.iter().find(|c| c.id == *course);
                    let (Some(coach), Some(course)) = (coach, course) else {
                        return Err("计划需要教练和课程。请先调整关联的训练计划".into());
                    };
                    if coach.gym != course.gym {
                        return Err("教练和课程必须属于同一场馆，请先调整关联计划".into());
                    }
                }
                Activity::Lesson { driving } => {
                    if driving.subject.trim().is_empty() {
                        return Err("请填写学车科目".into());
                    }
                }
            }
            if p.duration == 0 || u32::from(p.start) + u32::from(p.duration) > 1440 {
                return Err("请检查时长，计划须在当天结束".into());
            }
            if p.record
                .as_ref()
                .is_some_and(|r| !(1..=1440).contains(&r.minutes))
            {
                return Err("实际时长需为 1 到 1440 分钟".into());
            }
            if let Some(other) = previous
                && other.date == p.date
                && other.start + other.duration > p.start
            {
                return Err(format!(
                    "{} {}「{}」与 {}「{}」时间重叠",
                    p.date,
                    time(other.start),
                    other.title(self),
                    time(p.start),
                    p.title(self)
                ));
            }
            previous = Some(p);
        }
        Ok(())
    }
}
pub struct Store {
    path: PathBuf,
    _lock: fs::File,
}

impl Store {
    pub fn open() -> Result<(Self, Schedule), String> {
        let dir = dirs::data_local_dir()
            .ok_or("无法定位本机数据目录")?
            .join("RepBoard");
        Self::open_in(dir)
    }

    pub(crate) fn open_in(dir: PathBuf) -> Result<(Self, Schedule), String> {
        fs::create_dir_all(&dir).map_err(|e| format!("无法创建数据目录：{e}"))?;
        let lock = fs::File::create(dir.join("schedule.lock")).map_err(|e| e.to_string())?;
        lock.try_lock()
            .map_err(|_| "无法锁定课表，请关闭其他 RepBoard 窗口后重试")?;
        let store = Self {
            path: dir.join("schedule.json"),
            _lock: lock,
        };
        let schedule = match fs::read(&store.path) {
            Ok(data) => {
                let mut loaded: Schedule =
                    serde_json::from_slice(&data).map_err(|e| format!("课表文件格式错误：{e}"))?;
                loaded.validate()?;
                loaded
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let schedule = Schedule::default();
                store.save(&schedule)?;
                schedule
            }
            Err(e) => return Err(format!("读取课表失败：{e}")),
        };
        Ok((store, schedule))
    }

    pub fn save(&self, schedule: &Schedule) -> Result<(), String> {
        let tmp = self.path.with_extension("tmp");
        let bytes = serde_json::to_vec_pretty(schedule).map_err(|e| e.to_string())?;
        fs::write(&tmp, bytes)
            .and_then(|_| fs::rename(tmp, &self.path))
            .map_err(|e| format!("保存失败：{e}"))
    }
}

impl Schedule {
    pub fn example(first: NaiveDate, today: NaiveDate) -> Self {
        let mut data = Self::default();
        for (id, name, address) in [
            (1, "北岸 CrossFit", "滨江路 88 号"),
            (2, "原力训练馆", "体育中心 B 区"),
        ] {
            data.gyms.push(Gym {
                id,
                name: name.into(),
                address: address.into(),
            });
        }
        for (id, gym, name, specialty) in [
            (1, 1, "陈凯", "举重"),
            (2, 1, "林悦", "综合训练"),
            (3, 2, "Alex", "体操与耐力"),
        ] {
            data.coaches.push(Coach {
                id,
                gym,
                name: name.into(),
                specialty: specialty.into(),
            });
        }
        for (id, gym, name, kind, duration) in [
            (1, 1, "CrossFit WOD", Kind::Wod, 60),
            (2, 1, "奥林匹克举重", Kind::Strength, 75),
            (3, 2, "吊环与倒立", Kind::Gymnastics, 50),
            (4, 2, "划船耐力", Kind::Endurance, 45),
            (5, 1, "基础动作", Kind::Basics, 40),
        ] {
            data.courses.push(Course {
                id,
                gym,
                name: name.into(),
                kind,
                duration,
                description: String::new(),
            });
        }
        for day in 1..=31 {
            let Some(date) = first.with_day(day) else {
                break;
            };
            let (course, coach, start) = match date.weekday().num_days_from_monday() {
                0 => (1, 2, 420),
                1 => (2, 1, 1110),
                3 => (if day % 2 == 0 { 3 } else { 4 }, 3, 1050),
                5 => (if day <= 7 { 5 } else { 1 }, 2, 570),
                _ => continue,
            };
            let duration = data.course(course).duration;
            let record = (date < today).then(|| Record {
                minutes: duration,
                result: String::new(),
            });
            data.plans.push(Plan {
                id: day.into(),
                activity: Activity::Workout { coach, course },
                date,
                start,
                duration,
                notes: String::new(),
                record,
            });
        }
        data
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leap_day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2024, 2, 29).unwrap()
    }

    #[test]
    fn gym_coach_and_course_can_be_created_renamed_and_removed() {
        let today = leap_day();
        let mut data = Schedule::default();
        let gym = Gym {
            name: "北馆".into(),
            ..Default::default()
        };
        data = data.changed(&Item::Gym(gym), false, today).unwrap();
        let gym = data.gyms[0].id;
        let coach = Coach {
            gym,
            name: "林雪".into(),
            ..Default::default()
        };
        data = data.changed(&Item::Coach(coach), false, today).unwrap();
        let course = Course {
            id: 0,
            gym,
            name: "周末 WOD".into(),
            kind: Kind::Wod,
            duration: 60,
            description: "双人".into(),
        };
        data = data.changed(&Item::Course(course), false, today).unwrap();
        let mut coach = data.coaches[0].clone();
        coach.name = "教练林".into();
        data = data.changed(&Item::Coach(coach), false, today).unwrap();
        assert_eq!(data.coaches[0].name, "教练林");
        assert_eq!(data.available_gym(), Some(gym));
        assert!(
            data.changed(&Item::Gym(data.gym(gym).clone()), true, today)
                .is_err()
        );
        data = data
            .changed(&Item::Course(data.courses[0].clone()), true, today)
            .unwrap();
        data = data
            .changed(&Item::Coach(data.coaches[0].clone()), true, today)
            .unwrap();
        data = data
            .changed(&Item::Gym(data.gym(gym).clone()), true, today)
            .unwrap();
        assert!(data.gyms.is_empty());
    }

    #[test]
    fn rejects_mixed_gyms_and_referenced_deletions() {
        let today = leap_day();
        let data = Schedule::example(month(today), today);
        let mut plan = data.plans[0].clone();
        let Activity::Workout { coach, course } = &mut plan.activity else {
            unreachable!()
        };
        let course = data.course(*course);
        let current_coach = data.coach(*coach);
        assert!(
            data.changed(&Item::Course(course.clone()), true, today)
                .is_err()
        );
        assert!(
            data.changed(&Item::Coach(current_coach.clone()), true, today)
                .is_err()
        );
        *coach = data
            .coaches
            .iter()
            .find(|c| c.gym != course.gym)
            .unwrap()
            .id;
        assert!(data.changed(&Item::Plan(plan), false, today).is_err());
    }

    #[test]
    fn plans_can_touch_but_cannot_overlap_or_span_midnight() {
        let today = leap_day();
        let data = Schedule::example(month(today), today);
        let mut extra = data.plans[0].clone();
        extra.id = 0;
        extra.start += extra.duration - 1;
        assert!(
            data.changed(&Item::Plan(extra.clone()), false, today)
                .is_err()
        );
        extra.start += 1;
        assert!(
            data.changed(&Item::Plan(extra.clone()), false, today)
                .is_ok()
        );
        extra.start = 1439;
        assert!(data.changed(&Item::Plan(extra), false, today).is_err());
    }

    #[test]
    fn mixed_calendar_keeps_legacy_fields_and_detects_driving_conflicts() {
        let today = leap_day();
        let mut data = Schedule::example(month(today), today);
        let mut lesson = data.plans[0].clone();
        lesson.id = 0;
        lesson.activity = Activity::Lesson {
            driving: Driving {
                subject: "科目二".into(),
                location: "城东练车场".into(),
                instructor: "陈教练".into(),
            },
        };
        lesson.notes = "侧方停车".into();
        let error = data
            .changed(&Item::Plan(lesson.clone()), false, today)
            .err()
            .unwrap();
        assert!(error.contains("科目二"));
        lesson.start += lesson.duration;
        data = data
            .changed(&Item::Plan(lesson.clone()), false, today)
            .unwrap();
        let encoded = serde_json::to_value(&data).unwrap();
        let plans = encoded["plans"].as_array().unwrap();
        assert!(plans[0].get("course").is_some() && plans[0].get("coach").is_some());
        assert!(plans[0].get("driving").is_none());
        assert_eq!(plans[1]["driving"]["instructor"], "陈教练");
        assert!(plans[1].get("course").is_none());
        let mut loaded: Schedule = serde_json::from_value(encoded).unwrap();
        loaded.validate().unwrap();
        assert_eq!(loaded.plans[1].notes, "侧方停车");
        let before = loaded.month_chart(today, false, None).minutes;
        let removed = loaded
            .changed(&Item::Plan(loaded.plans[1].clone()), true, today)
            .unwrap();
        assert_eq!(removed.month_chart(today, false, None).minutes, before);
        assert_eq!(removed.month_chart(today, true, None).minutes, vec![0; 29]);
        assert_eq!(removed.plans.len(), data.plans.len() - 1);
    }

    #[test]
    fn chart_counts_only_logged_minutes_and_combines_sessions() {
        let today = leap_day();
        let mut data = Schedule::example(month(today), today);
        data.plans.clear();
        let mut plan = Plan {
            id: 0,
            date: today,
            activity: Activity::Workout {
                coach: 1,
                course: 1,
            },
            start: 540,
            duration: 60,
            notes: String::new(),
            record: None,
        };
        data = data
            .changed(&Item::Plan(plan.clone()), false, today)
            .unwrap();
        assert_eq!(data.month_chart(today, false, None).minutes, vec![0; 29]);
        plan.id = data.plans[0].id;
        plan.record = Some(Record {
            minutes: 38,
            result: "5 轮".into(),
        });
        data = data
            .changed(&Item::Plan(plan.clone()), false, today)
            .unwrap();
        plan.id = 0;
        plan.start = 1080;
        data = data
            .changed(&Item::Plan(plan.clone()), false, today)
            .unwrap();
        assert_eq!(data.month_chart(today, false, None).minutes[28], 76);
        plan.date = today + Duration::days(1);
        assert!(data.changed(&Item::Plan(plan), false, today).is_err());
        let bytes = serde_json::to_vec(&data).unwrap();
        let mut loaded: Schedule = serde_json::from_slice(&bytes).unwrap();
        loaded.validate().unwrap();
        assert_eq!(loaded.month_chart(today, false, None).minutes[28], 76);
        assert_eq!(
            loaded
                .month_chart(today + Duration::days(1), false, None)
                .minutes,
            vec![0; 31]
        );
        let mut first = loaded.plans[0].clone();
        first.record = None;
        let updated = loaded.changed(&Item::Plan(first), false, today).unwrap();
        assert_eq!(updated.month_chart(today, false, None).minutes[28], 38);
    }
}

#[cfg(test)]
#[test]
fn saves_and_reopens_without_overwriting_invalid_data() {
    let dir = std::env::temp_dir().join(format!(
        "cf-test-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    let date = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
    let (store, empty) = Store::open_in(dir.clone()).unwrap();
    assert!(empty.gyms.is_empty());
    assert!(Store::open_in(dir.clone()).is_err());
    let example = Schedule::example(date, date + Duration::days(25));
    store.save(&example).unwrap();
    drop(store);
    let (store, loaded) = Store::open_in(dir.clone()).unwrap();
    assert_eq!(
        loaded.month_chart(date, false, None).minutes,
        example.month_chart(date, false, None).minutes
    );
    let file = store.path.clone();
    drop(store);
    fs::write(&file, "invalid").unwrap();
    assert!(Store::open_in(dir.clone()).is_err());
    assert_eq!(fs::read_to_string(file).unwrap(), "invalid");
    fs::remove_dir_all(dir).unwrap();
}
