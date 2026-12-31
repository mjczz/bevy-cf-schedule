use crate::schedule::Id;
use crate::{
    board::{BLUE, MUTED},
    schedule::*,
};
use bevy_egui::egui::*;
use chrono::{Local, NaiveDate};

pub enum Dialog {
    Edit {
        item: Item,
        gym: Id,
        date: String,
        start: String,
        deleting: bool,
    },
    Log(Id, Option<Record>),
    Day(NaiveDate),
    BatchDelete(Vec<Item>),
    Setup,
    Example,
}

pub enum Action {
    Wait,
    Cancel,
    Open(Dialog),
    Apply(Result<Schedule, String>),
}

pub fn primary(label: &str) -> Button<'_> {
    Button::new(RichText::new(label).color(Color32::WHITE))
        .fill(BLUE)
        .corner_radius(7)
        .min_size(vec2(94., 36.))
}

pub fn danger(ui: &mut Ui, label: &str) -> bool {
    ui.button(RichText::new(label).color(Color32::from_rgb(189, 49, 67)))
        .clicked()
}

fn field(ui: &mut Ui, label: &str, value: &mut String) {
    ui.label(label);
    ui.add(
        TextEdit::singleline(value)
            .desired_width(f32::INFINITY)
            .margin(vec2(9., 7.)),
    );
}

fn notes(ui: &mut Ui, label: &str, value: &mut String) {
    ui.label(label);
    ui.add(
        TextEdit::multiline(value)
            .desired_rows(2)
            .desired_width(f32::INFINITY)
            .margin(vec2(9., 7.)),
    );
}

fn minutes(ui: &mut Ui, n: &mut u16) {
    ui.add(DragValue::new(n).range(1..=1440).suffix(" 分钟"));
}

fn select<'a>(
    ui: &mut Ui,
    label: &str,
    value: &mut Id,
    options: impl Iterator<Item = (Id, &'a str)> + Clone,
) -> bool {
    let original = *value;
    let selected = options
        .clone()
        .find(|(id, _)| *id == original)
        .map_or("请选择", |(_, name)| name);
    ui.label(label);
    ComboBox::from_id_salt(label)
        .width(ui.available_width())
        .selected_text(selected)
        .show_ui(ui, |ui| {
            for (id, name) in options {
                ui.selectable_value(value, id, name);
            }
        });
    *value != original
}

fn select_gym(ui: &mut Ui, data: &Schedule, id: &mut Id) -> bool {
    select(
        ui,
        "训练场馆",
        id,
        data.gyms.iter().map(|g| (g.id, g.name.as_str())),
    )
}

fn form(
    ui: &mut Ui,
    item: &mut Item,
    gym: &mut Id,
    date: &mut String,
    start: &mut String,
    data: &Schedule,
) {
    match item {
        Item::Gym(g) => {
            field(ui, "场馆名称", &mut g.name);
            field(ui, "地址", &mut g.address);
        }
        Item::Coach(c) => {
            select_gym(ui, data, &mut c.gym);
            field(ui, "教练姓名", &mut c.name);
            field(ui, "专长", &mut c.specialty);
        }
        Item::Course(c) => {
            select_gym(ui, data, &mut c.gym);
            field(ui, "课程名称", &mut c.name);
            ui.horizontal(|ui| {
                ComboBox::from_label("类型")
                    .selected_text(c.kind.label())
                    .show_ui(ui, |ui| {
                        for k in Kind::ALL {
                            ui.selectable_value(&mut c.kind, k, k.label());
                        }
                    });
                ui.add_space(18.);
                ui.label("默认时长");
                minutes(ui, &mut c.duration);
            });
            notes(ui, "训练内容", &mut c.description);
        }
        Item::Plan(p) => {
            ui.columns(2, |cols| {
                field(&mut cols[0], "日期（年-月-日）", date);
                field(&mut cols[1], "开始时间（时:分）", start);
            });
            match &mut p.activity {
                Activity::Lesson { driving } => {
                    ui.label("学车科目");
                    ui.horizontal(|ui| {
                        for subject in ["科目一", "科目二", "科目三", "科目四"] {
                            ui.selectable_value(&mut driving.subject, subject.into(), subject);
                        }
                    });
                    ui.add(
                        TextEdit::singleline(&mut driving.subject)
                            .desired_width(f32::INFINITY)
                            .margin(vec2(9., 7.))
                            .hint_text("也可自填，例如：科二 · 倒车入库"),
                    );
                    field(ui, "驾校 / 练车地点（选填）", &mut driving.location);
                    field(ui, "教练（选填）", &mut driving.instructor);
                }
                Activity::Workout { coach, course } => {
                    if select_gym(ui, data, gym) {
                        *coach = 0;
                        *course = 0;
                    }
                    let coaches = data
                        .coaches
                        .iter()
                        .filter(|c| c.gym == *gym)
                        .map(|c| (c.id, c.name.as_str()));
                    let courses = data
                        .courses
                        .iter()
                        .filter(|c| c.gym == *gym)
                        .map(|c| (c.id, c.name.as_str()));
                    if coaches.clone().next().is_none() || courses.clone().next().is_none() {
                        ui.colored_label(
                            Color32::DARK_RED,
                            "请先为该场馆添加教练和课程，或切换场馆",
                        );
                    }
                    select(ui, "教练", coach, coaches);
                    if select(ui, "课程", course, courses) {
                        p.duration = data.course(*course).duration;
                    }
                    if *course != 0 {
                        let c = data.course(*course);
                        if !c.description.is_empty() {
                            ui.label(RichText::new(&c.description).color(MUTED));
                        }
                    }
                }
            }
            ui.horizontal(|ui| {
                ui.label("计划时长");
                minutes(ui, &mut p.duration);
            });
            if p.driving() {
                notes(ui, "学习内容 / 备注", &mut p.notes);
            } else {
                notes(ui, "训练安排 / 备注", &mut p.notes);
            }
        }
    }
}

fn parse_start(start: &str) -> Result<u16, String> {
    let err = "请用 24 小时制填写时间，例如 09:30";
    let (h, m) = start.trim().split_once([':', '：']).ok_or(err)?;
    let hour = h.parse::<u16>().map_err(|_| err)?;
    let minute = m.parse::<u16>().map_err(|_| err)?;
    if hour >= 24 || minute >= 60 {
        return Err(err.into());
    }
    Ok(hour * 60 + minute)
}

impl Dialog {
    pub fn edit(item: Item, data: &Schedule) -> Self {
        let (gym, date, start) = match &item {
            Item::Plan(p) => {
                let gym = match p.activity {
                    Activity::Workout { course, .. } => data.course(course).gym,
                    Activity::Lesson { .. } => 0,
                };
                (gym, p.date.to_string(), time(p.start))
            }
            _ => (0, String::new(), String::new()),
        };
        Self::Edit {
            item,
            gym,
            date,
            start,
            deleting: false,
        }
    }

    pub fn delete(item: Item, data: &Schedule) -> Self {
        let mut dialog = Self::edit(item, data);
        if let Self::Edit { deleting, .. } = &mut dialog {
            *deleting = true;
        }
        dialog
    }

    pub fn plan(date: NaiveDate, data: &Schedule) -> Self {
        let Some(gym) = data.available_gym() else {
            return Self::Setup;
        };
        let course = data.courses.iter().find(|c| c.gym == gym).unwrap();
        let coach = data.coaches.iter().find(|c| c.gym == gym).unwrap();
        Self::new_plan(
            date,
            data,
            Activity::Workout {
                coach: coach.id,
                course: course.id,
            },
            course.duration,
        )
    }

    pub fn driving(date: NaiveDate, data: &Schedule) -> Self {
        let driving = Driving {
            subject: "科目二".into(),
            location: String::new(),
            instructor: String::new(),
        };
        Self::new_plan(date, data, Activity::Lesson { driving }, 60)
    }

    fn new_plan(date: NaiveDate, data: &Schedule, activity: Activity, duration: u16) -> Self {
        let start = data
            .plans
            .iter()
            .filter(|p| p.date == date)
            .map(|p| p.start + p.duration)
            .max()
            .unwrap_or(540)
            .min(1439);
        Self::edit(
            Item::Plan(Plan {
                id: 0,
                date,
                start,
                activity,
                duration,
                notes: String::new(),
                record: None,
            }),
            data,
        )
    }

    pub fn log(plan: &Plan) -> Self {
        Self::Log(
            plan.id,
            Some(plan.record.clone().unwrap_or(Record {
                minutes: plan.duration,
                result: String::new(),
            })),
        )
    }

    pub fn show(
        &mut self,
        ctx: &Context,
        data: &Schedule,
        error: &str,
        month: NaiveDate,
    ) -> Action {
        let today = Local::now().date_naive();
        let frame = Frame::new()
            .fill(Color32::WHITE)
            .corner_radius(16)
            .inner_margin(24);
        let response = Modal::new("editor".into()).frame(frame).show(ctx, |ui| {
            ui.set_width(416.);
            ui.spacing_mut().item_spacing.y = 9.;
            ScrollArea::vertical()
                .max_height(ctx.content_rect().height() - 84.)
                .min_scrolled_height(ctx.content_rect().height() - 84.)
                .show(ui, |ui| self.content(ui, data, error, month, today))
                .inner
        });
        if response.should_close() {
            Action::Cancel
        } else {
            response.inner
        }
    }

    fn content(
        &mut self,
        ui: &mut Ui,
        data: &Schedule,
        error: &str,
        month: NaiveDate,
        today: NaiveDate,
    ) -> Action {
        let mut action = Action::Wait;
        match self {
            Self::Setup => {
                ui.heading("先准备场馆资料");
                ui.label("安排训练前，请为同一场馆添加至少一名教练和一门课程。");
                if ui.add(primary("知道了")).clicked() {
                    action = Action::Cancel;
                }
            }
            Self::BatchDelete(items) => {
                ui.heading(format!("批量删除 {} 项", items.len()));
                let records = items
                    .iter()
                    .filter(|v| matches!(v,Item::Plan(p) if p.record.is_some()))
                    .count();
                if records > 0 {
                    ui.colored_label(
                        Color32::DARK_RED,
                        format!("将同时删除 {records} 条完成记录，记录曲线会随之更新。"),
                    );
                }
                let mut blocked = false;
                ScrollArea::vertical()
                    .id_salt("delete_preview")
                    .max_height(244.)
                    .show(ui, |ui| {
                        for item in items.iter() {
                            ui.label(item.summary(data));
                            if let Some(reason) = item.references(data) {
                                ui.colored_label(Color32::DARK_RED, reason);
                                blocked = true;
                            }
                            ui.separator();
                        }
                    });
                if blocked {
                    ui.label(
                        "本次所选条目中有资料仍在使用。请先解除关联或取消勾选，整批数据都会保留。",
                    );
                    if ui.button("返回列表").clicked() {
                        action = Action::Cancel;
                    }
                } else {
                    footer(ui, error, "确认批量删除", &mut action, || {
                        data.delete_many(items)
                    });
                }
            }
            Self::Example => {
                ui.heading("载入示例数据");
                ui.label("将添加一组虚构的场馆、教练、课程和训练计划，包含已完成的训练记录。可以逐条编辑或删除。");
                footer(ui, error, "载入示例", &mut action, || {
                    Ok(Schedule::example(month, today))
                });
            }
            Self::Day(date) => {
                ui.heading(date.format("%Y年%m月%d日").to_string());
                for p in data.plans.iter().filter(|p| p.date == *date) {
                    ui.group(|ui| {
                        ui.set_width(380.);
                        ui.label(format!(
                            "{} – {}    {}",
                            time(p.start),
                            time(p.start + p.duration),
                            p.title(data)
                        ));
                        ui.label(p.details(data));
                        if !p.notes.is_empty() {
                            ui.label(&p.notes);
                        }
                        ui.horizontal(|ui| {
                            if ui.button("编辑计划").clicked() {
                                action = Action::Open(Self::edit(Item::Plan(p.clone()), data));
                            }
                            if ui.button("复制到下周").clicked() {
                                let mut copy = p.clone();
                                copy.id = 0;
                                copy.date += chrono::Duration::weeks(1);
                                copy.record = None;
                                action = Action::Open(Self::edit(Item::Plan(copy), data));
                            }
                            if p.date <= today
                                && ui
                                    .button(if p.record.is_some() {
                                        "查看记录"
                                    } else if p.driving() {
                                        "登记学车"
                                    } else {
                                        "登记训练"
                                    })
                                    .clicked()
                            {
                                action = Action::Open(Self::log(p));
                            }
                            if danger(ui, "删除") {
                                action = Action::Open(Self::delete(Item::Plan(p.clone()), data));
                            }
                        });
                    });
                }
                ui.horizontal(|ui| {
                    if ui.add(primary("添加训练")).clicked() {
                        action = Action::Open(Self::plan(*date, data));
                    }
                    if ui.button("＋ 学车").clicked() {
                        action = Action::Open(Self::driving(*date, data));
                    }
                    if ui.button("关闭").clicked() {
                        action = Action::Cancel;
                    }
                });
            }
            Self::Edit {
                item,
                gym,
                date,
                start,
                deleting,
            } => {
                let existing = item.id() != 0;
                let verb = if *deleting {
                    "删除"
                } else if existing {
                    "编辑"
                } else {
                    "新建"
                };
                ui.heading(format!("{verb}{}", item.label()));
                ui.add_space(5.);
                if *deleting {
                    let summary = item.summary(data);
                    ui.label(summary);
                    ui.label(if matches!(item,Item::Plan(p) if p.record.is_some()) {
                        "确认删除该计划及其完成记录？"
                    } else {
                        "确认删除该条目？"
                    });
                } else {
                    form(ui, item, gym, date, start, data);
                    if existing && danger(ui, "删除") {
                        *deleting = true;
                        return action;
                    }
                }
                footer(
                    ui,
                    error,
                    if *deleting { "确认删除" } else { "保存" },
                    &mut action,
                    || {
                        if !*deleting && let Item::Plan(p) = item {
                            p.date = NaiveDate::parse_from_str(date.trim(), "%Y-%m-%d")
                                .map_err(|_| "日期无效，请使用年-月-日格式")?;
                            if !(1..=9999).contains(&chrono::Datelike::year(&p.date)) {
                                return Err("年份范围为 1 至 9999".into());
                            }
                            p.start = parse_start(start)?;
                        }
                        data.changed(item, *deleting, today)
                    },
                );
            }
            Self::Log(id, record) => {
                let plan = data.plan(*id);
                ui.heading(if plan.driving() {
                    "学车记录"
                } else {
                    "训练记录"
                });
                ui.label(format!(
                    "{}   {}   {}",
                    plan.date,
                    time(plan.start),
                    plan.title(data)
                ));
                if let Some(r) = record {
                    ui.horizontal(|ui| {
                        ui.label("实际时长");
                        minutes(ui, &mut r.minutes);
                    });
                    notes(
                        ui,
                        if plan.driving() {
                            "练习情况 / 教练反馈"
                        } else {
                            "训练成绩 / 感受"
                        },
                        &mut r.result,
                    );
                    if plan.record.is_some() && danger(ui, "删除记录") {
                        *record = None;
                        return action;
                    }
                } else {
                    ui.label("确认删除记录并将计划恢复为未完成？");
                }
                footer(
                    ui,
                    error,
                    if record.is_some() {
                        "保存记录"
                    } else {
                        "确认删除记录"
                    },
                    &mut action,
                    || {
                        let mut updated = plan.clone();
                        updated.record = record.clone();
                        data.changed(&Item::Plan(updated), false, today)
                    },
                );
            }
        }

        action
    }
}

fn footer(
    ui: &mut Ui,
    error: &str,
    submit: &str,
    action: &mut Action,
    save: impl FnOnce() -> Result<Schedule, String>,
) {
    if !error.is_empty() {
        ui.colored_label(Color32::DARK_RED, error);
    }
    ui.add_space(6.);
    ui.horizontal(|ui| {
        if ui.add(primary(submit)).clicked() {
            *action = Action::Apply(save());
        }
        if ui.button("取消").clicked() {
            *action = Action::Cancel;
        }
    });
}
