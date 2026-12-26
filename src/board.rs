use crate::schedule::Id;
use crate::{
    editor::{Action, Dialog, primary},
    schedule::*,
};
use bevy::prelude::Resource;
use bevy_egui::egui::{self, *};
use chrono::Months;
use chrono::{Datelike, Duration, Local, NaiveDate};

pub const BLUE: Color32 = Color32::from_rgb(43, 91, 232);
pub const INK: Color32 = Color32::from_rgb(24, 33, 53);
pub const MUTED: Color32 = Color32::from_rgb(94, 108, 132);
const PAPER: Color32 = Color32::from_rgb(246, 248, 252);
const RULE: Color32 = Color32::from_rgb(223, 228, 238);
const WHITE: Color32 = Color32::WHITE;
const TINT: Color32 = Color32::from_rgb(234, 240, 255);
pub const DAYS: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];

impl Kind {
    // Card background, category marker and title ink.
    pub fn colors(self) -> (Color32, Color32, Color32) {
        match self {
            Self::Wod => (
                Color32::from_rgb(227, 238, 255),
                Color32::from_rgb(65, 125, 244),
                Color32::from_rgb(26, 71, 156),
            ),
            Self::Strength => (
                Color32::from_rgb(255, 237, 216),
                Color32::from_rgb(241, 144, 48),
                Color32::from_rgb(150, 70, 10),
            ),
            Self::Gymnastics => (
                Color32::from_rgb(238, 231, 255),
                Color32::from_rgb(151, 105, 231),
                Color32::from_rgb(100, 58, 173),
            ),
            Self::Endurance => (
                Color32::from_rgb(216, 246, 237),
                Color32::from_rgb(25, 177, 140),
                Color32::from_rgb(9, 109, 86),
            ),
            Self::Basics => (
                Color32::from_rgb(255, 229, 235),
                Color32::from_rgb(240, 107, 140),
                Color32::from_rgb(169, 53, 87),
            ),
        }
    }
}

pub fn configure(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let cjk = [
        "/System/Library/Fonts/STHeiti Medium.ttc",
        "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
        "C:/Windows/Fonts/msyh.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
    ];
    if let Some(data) = cjk.iter().find_map(|path| std::fs::read(path).ok()) {
        fonts
            .font_data
            .insert("cjk".into(), FontData::from_owned(data).into());
        for names in fonts.families.values_mut() {
            names.push("cjk".into());
        }
    } else {
        eprintln!("请安装中文字体 Noto Sans CJK");
    }
    let mut bold = fonts.families[&FontFamily::Proportional].clone();
    if let Some(data) = [
        "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
        "C:/Windows/Fonts/arialbd.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    ]
    .iter()
    .find_map(|p| std::fs::read(p).ok())
    {
        fonts
            .font_data
            .insert("bold".into(), FontData::from_owned(data).into());
        bold.insert(0, "bold".into());
    }
    fonts
        .families
        .insert(FontFamily::Name("display".into()), bold);
    ctx.set_fonts(fonts);
    ctx.set_theme(Theme::Light);
    ctx.global_style_mut(|s| {
        s.visuals.override_text_color = Some(INK);
        s.visuals.selection.bg_fill = Color32::from_rgb(186, 207, 255);
        s.visuals.widgets.active.bg_stroke = Stroke::new(1., BLUE);
        s.visuals.widgets.hovered.bg_stroke = Stroke::new(1., BLUE);
        s.visuals.widgets.inactive.weak_bg_fill = WHITE;
        s.visuals.widgets.inactive.bg_stroke = Stroke::new(1., RULE);
        s.visuals.widgets.hovered.weak_bg_fill = TINT;
        s.visuals.widgets.active.weak_bg_fill = TINT;
        s.visuals.widgets.inactive.corner_radius = 7.into();
        s.visuals.widgets.hovered.corner_radius = 7.into();
        s.visuals.widgets.active.corner_radius = 7.into();
        s.visuals.extreme_bg_color = PAPER;
        s.spacing.button_padding = vec2(9., 5.);
        s.spacing.interact_size.y = 32.;
        s.spacing.item_spacing = vec2(8., 8.);
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(15.));
        s.text_styles
            .insert(TextStyle::Button, FontId::proportional(15.));
    });
}

fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

fn box_at(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}

fn line(p: &Painter, a: Pos2, b: Pos2) {
    p.line_segment([a, b], Stroke::new(1., RULE));
}

fn barbell(p: &Painter, c: Pos2, color: Color32, scale: f32) {
    for (x, w, h) in [
        (0., 30., 2.5),
        (-8., 4., 18.),
        (8., 4., 18.),
        (-12., 2., 11.),
        (12., 2., 11.),
    ] {
        p.rect_filled(
            Rect::from_center_size(c + vec2(x, 0.) * scale, vec2(w, h) * scale),
            1.,
            color,
        );
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Calendar,
    Plans,
    Chart,
    Gyms,
    Coaches,
    Courses,
}

impl Page {
    fn title(self) -> &'static str {
        match self {
            Self::Calendar => "训练日历",
            Self::Plans => "我的训练计划",
            Self::Chart => "训练曲线",
            Self::Gyms => "训练场馆",
            Self::Coaches => "教练管理",
            Self::Courses => "课程管理",
        }
    }

    fn icon(self, p: &Painter, c: Pos2, color: Color32) {
        let stroke = Stroke::new(1.65, color);
        let path = |points: &[(f32, f32)]| {
            p.add(Shape::line(
                points.iter().map(|&(x, y)| c + vec2(x, y)).collect(),
                stroke,
            ));
        };
        let square = |x, y, w, h| {
            p.rect_stroke(
                box_at(c.x + x, c.y + y, w, h),
                3,
                stroke,
                StrokeKind::Middle,
            );
        };
        match self {
            Self::Calendar => {
                square(-9., -8., 18., 17.);
                path(&[(-9., -3.), (9., -3.)]);
                for x in [-5., 5.] {
                    path(&[(x, -10.), (x, -6.)]);
                }
                for x in [-4., 1.] {
                    for y in [1., 5.] {
                        p.circle_filled(c + vec2(x, y), 1., color);
                    }
                }
            }
            Self::Plans => {
                square(-8., -8., 16., 18.);
                p.rect_filled(box_at(c.x - 4., c.y - 10., 8., 5.), 2, color);
                path(&[(-4., 1.), (-1., 4.), (4., -1.)]);
            }
            Self::Chart => {
                path(&[(-10., -9.), (-10., 8.), (10., 8.)]);
                path(&[(-7., 3.), (-2., -3.), (2., 0.), (9., -8.)]);
            }
            Self::Gyms => {
                path(&[(-10., -2.), (0., -10.), (10., -2.)]);
                path(&[(-8., -3.), (-8., 8.), (8., 8.), (8., -3.)]);
                path(&[(-3., 8.), (-3., 1.), (3., 1.), (3., 8.)]);
            }
            Self::Coaches => {
                p.circle_stroke(c - vec2(2., 5.), 4., stroke);
                path(&[
                    (-9., 8.),
                    (-8., 4.),
                    (-5., 2.),
                    (1., 2.),
                    (4., 4.),
                    (5., 8.),
                ]);
                path(&[(5., -8.), (7., -6.), (7., -3.), (5., -1.)]);
                path(&[(7., 2.), (10., 5.), (10., 8.)]);
            }
            Self::Courses => barbell(p, c, color, 0.74),
        }
    }
}

#[derive(Resource)]
pub struct Board {
    month: NaiveDate,
    data: Schedule,
    store: Result<Store, String>,
    page: Page,
    filter: Option<Id>,
    status: Option<bool>,
    dialog: Option<Dialog>,
    error: String,
}

impl Board {
    pub fn new(month: NaiveDate) -> Self {
        let (store, data) = match Store::open() {
            Ok((store, data)) => (Ok(store), data),
            Err(e) => (Err(e), Schedule::default()),
        };
        Self {
            month,
            data,
            store,
            page: Page::Calendar,
            filter: None,
            status: None,
            dialog: None,
            error: String::new(),
        }
    }

    pub fn show(&mut self, ctx: &Context) {
        let today = Local::now().date_naive();
        let mut root = Ui::new(
            ctx.clone(),
            egui::Id::new("root"),
            UiBuilder::new()
                .layer_id(LayerId::background())
                .max_rect(ctx.content_rect()),
        );
        CentralPanel::default()
            .frame(Frame::NONE.fill(PAPER))
            .show(&mut root, |ui| {
                if let Err(e) = &self.store {
                    ui.centered_and_justified(|ui| ui.colored_label(Color32::DARK_RED, e));
                    return;
                }
                let bounds = ui.max_rect();
                let width = if bounds.width() < 1150. { 180. } else { 210. };
                self.navigation(ui, width);
                let area = Rect::from_min_max(pos2(width + 28., 24.), bounds.max - vec2(28., 24.));
                let mut body = ui.new_child(UiBuilder::new().max_rect(area));
                let ui = &mut body;
                self.header(ui, today);
                ui.add_space(14.);
                match self.page {
                    Page::Calendar | Page::Chart => {
                        self.date_bar(ui, today);
                        ui.add_space(12.);
                        let r = ui.available_rect_before_wrap();
                        if self.page == Page::Calendar {
                            self.calendar(ui, r, today);
                        } else {
                            self.chart(ui, r);
                        }
                    }
                    _ => self.list(ui, today),
                }
            });
        if let Some(mut dialog) = self.dialog.take() {
            match dialog.show(ctx, &self.data, &self.error, self.month) {
                Action::Cancel => self.error.clear(),
                Action::Open(next) => {
                    self.error.clear();
                    self.dialog = Some(next);
                }
                Action::Wait => self.dialog = Some(dialog),
                Action::Apply(next) => {
                    let result = next.and_then(|data| {
                        self.store.as_ref().map_err(Clone::clone)?.save(&data)?;
                        if let Dialog::Edit {
                            item: Item::Plan(plan),
                            deleting: false,
                            ..
                        } = &dialog
                        {
                            self.month = month(plan.date);
                        }
                        self.data = data;
                        self.filter = None;
                        self.status = None;
                        Ok(())
                    });
                    if let Err(e) = result {
                        self.error = e;
                        self.dialog = Some(dialog);
                    } else {
                        self.error.clear();
                    }
                }
            }
        }
    }

    fn navigation(&mut self, ui: &mut Ui, width: f32) {
        let p = ui.painter().clone();
        let bottom = ui.max_rect().bottom();
        p.rect_filled(box_at(0., 0., width, bottom), 0, WHITE);
        line(&p, pos2(width, 0.), pos2(width, bottom));
        p.rect_filled(box_at(19., 26., 36., 36.), 10, BLUE);
        barbell(&p, pos2(37., 44.), WHITE, 0.93);
        p.text(
            pos2(65., 44.),
            Align2::LEFT_CENTER,
            "REPBOARD",
            bold(if width < 190. { 18. } else { 21. }),
            INK,
        );
        for (i, page) in [
            Page::Calendar,
            Page::Plans,
            Page::Chart,
            Page::Gyms,
            Page::Coaches,
            Page::Courses,
        ]
        .into_iter()
        .enumerate()
        {
            let y = 100. + i as f32 * 53. + if i >= 3 { 55. } else { 0. };
            let r = box_at(13., y, width - 26., 45.);
            let resp = ui
                .interact(r, ui.id().with(page.title()), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if resp.clicked() {
                self.page = page;
                self.filter = None;
            }
            let active = self.page == page;
            let fg = if active { BLUE } else { MUTED };
            if active || resp.hovered() || resp.has_focus() {
                p.rect_filled(r, 9, if active { TINT } else { PAPER });
            }
            page.icon(&p, r.left_center() + vec2(23., 0.), fg);
            p.text(
                r.left_center() + vec2(45., 0.),
                Align2::LEFT_CENTER,
                page.title(),
                FontId::proportional(16.),
                fg,
            );
        }
        line(&p, pos2(24., 271.), pos2(width - 24., 271.));
        p.text(
            pos2(28., 294.),
            Align2::LEFT_CENTER,
            "场馆资料",
            FontId::proportional(13.),
            MUTED,
        );
        p.text(
            pos2(24., bottom - 32.),
            Align2::LEFT_CENTER,
            "CrossFit 训练手册",
            bold(14.),
            MUTED,
        );
    }

    fn header(&mut self, ui: &mut Ui, today: NaiveDate) {
        ui.horizontal(|ui| {
            ui.set_height(44.);
            ui.label(RichText::new(self.page.title()).font(bold(27.)));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mut target = self.page;
                if matches!(target, Page::Plans | Page::Calendar)
                    && self.data.available_gym().is_none()
                {
                    target = if self.data.gyms.is_empty() {
                        Page::Gyms
                    } else if self.data.coaches.is_empty() {
                        Page::Coaches
                    } else {
                        Page::Courses
                    };
                    ui.label(RichText::new("首次排课").color(MUTED));
                }
                let label = match target {
                    Page::Gyms => "＋ 新建场馆",
                    Page::Coaches => "＋ 新建教练",
                    Page::Courses => "＋ 新建课程",
                    _ => "＋ 新建计划",
                };
                if self.page != Page::Chart && ui.add_sized([126., 42.], primary(label)).clicked() {
                    let gym = self
                        .filter
                        .or_else(|| {
                            self.data
                                .coaches
                                .first()
                                .filter(|_| target == Page::Courses)
                                .map(|c| c.gym)
                        })
                        .or_else(|| self.data.gyms.first().map(|g| g.id))
                        .unwrap_or(0);
                    self.dialog = Some(match target {
                        Page::Gyms => Dialog::edit(Item::Gym(Gym::default()), &self.data),
                        Page::Coaches | Page::Courses if gym == 0 => {
                            Dialog::edit(Item::Gym(Gym::default()), &self.data)
                        }
                        Page::Coaches => Dialog::edit(
                            Item::Coach(Coach {
                                gym,
                                ..Default::default()
                            }),
                            &self.data,
                        ),
                        Page::Courses => Dialog::edit(
                            Item::Course(Course {
                                id: 0,
                                gym,
                                name: String::new(),
                                kind: Kind::Wod,
                                duration: 60,
                                description: String::new(),
                            }),
                            &self.data,
                        ),
                        _ => Dialog::plan(
                            if self.page == Page::Plans || self.month == month(today) {
                                today
                            } else {
                                self.month
                            },
                            &self.data,
                        ),
                    });
                }
                if self.data.gyms.is_empty()
                    && self.page == Page::Calendar
                    && ui.button("载入示例").clicked()
                {
                    self.dialog = Some(Dialog::Example);
                }
            });
        });
    }

    fn date_bar(&mut self, ui: &mut Ui, today: NaiveDate) {
        ui.horizontal(|ui| {
            ui.set_height(36.);
            if ui.button(" ‹ ").on_hover_text("上个月").clicked() {
                self.month = self
                    .month
                    .checked_sub_months(Months::new(1))
                    .filter(|d| d.year() > 0)
                    .unwrap_or(self.month);
            }
            ui.label(
                RichText::new(format!(
                    "{}年 {:02}月",
                    self.month.year(),
                    self.month.month()
                ))
                .font(bold(20.)),
            );
            if ui.button(" › ").on_hover_text("下个月").clicked() {
                self.month = self
                    .month
                    .checked_add_months(Months::new(1))
                    .filter(|d| d.year() <= 9999)
                    .unwrap_or(self.month);
            }
            if ui.button(" 本月 ").clicked() {
                self.month = month(today);
            }
            if self.page == Page::Calendar {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let small = ui.available_width() < 480.;
                    ui.spacing_mut().item_spacing.x = if small { 4. } else { 8. };
                    for k in Kind::ALL.into_iter().rev() {
                        ui.label(
                            RichText::new(k.label())
                                .size(if small { 12. } else { 14. })
                                .color(MUTED),
                        );
                        let (rect, _) = ui.allocate_exact_size(vec2(10., 10.), Sense::hover());
                        ui.painter().circle_filled(rect.center(), 4.5, k.colors().1);
                        if !small {
                            ui.add_space(5.);
                        }
                    }
                });
            }
        });
    }

    fn calendar(&mut self, ui: &mut Ui, r: Rect, today: NaiveDate) {
        let p = ui.painter().clone();
        panel(&p, r);
        let first = monday(self.month);
        let days = (self.month + Months::new(1) - first).num_days();
        let rows = (days + 6) / 7;
        let w = r.width() / 7.;
        let h = (r.height() - 40.) / rows as f32;
        let top = r.top() + 40.;
        for (n, day) in DAYS.iter().enumerate() {
            let x = r.left() + w * n as f32;
            p.text(
                pos2(x + w / 2., top - 20.),
                Align2::CENTER_CENTER,
                day,
                FontId::proportional(14.),
                MUTED,
            );
            if n > 0 {
                line(&p, pos2(x, top), pos2(x, r.bottom()));
            }
        }
        for row in 0..rows {
            let y = top + row as f32 * h;
            line(&p, pos2(r.left(), y), pos2(r.right(), y));
            for d in 0..7 {
                let date = first + Duration::days(row * 7 + d);
                let cell = box_at(r.left() + w * d as f32, y, w, h).shrink(1.);
                let resp = ui
                    .interact(cell, ui.id().with(date), Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand);
                let same = month(date) == self.month;
                let active = date == today;
                let hot = resp.hovered() || resp.has_focus();
                if hot || active || !same {
                    p.rect_filled(cell, 6, if hot || active { TINT } else { PAPER });
                }
                let c = cell.min + vec2(19., 17.);
                if active {
                    p.circle_filled(c, 13., BLUE);
                }
                let color = if active {
                    WHITE
                } else if same {
                    INK
                } else {
                    Color32::from_gray(168)
                };
                p.text(c, Align2::CENTER_CENTER, date.day(), bold(15.), color);
                if hot {
                    p.text(
                        cell.right_top() + vec2(-9., 17.),
                        Align2::RIGHT_CENTER,
                        "+",
                        bold(19.),
                        BLUE,
                    );
                }
                let plans: Vec<_> = self.data.plans.iter().filter(|p| p.date == date).collect();
                let max = (((h - 34.) / 25.) as usize).max(1);
                for (i, plan) in plans.iter().take(max).enumerate() {
                    let slot = box_at(
                        cell.left() + 5.,
                        y + 34. + i as f32 * 25.,
                        cell.width() - 10.,
                        22.,
                    );
                    if i + 1 == max && plans.len() > max {
                        p.text(
                            slot.left_center() + vec2(4., 0.),
                            Align2::LEFT_CENTER,
                            format!("另有 {} 项", plans.len() - i),
                            FontId::proportional(13.),
                            BLUE,
                        );
                        break;
                    }
                    let course = self.data.course(plan.course);
                    let (bg, mark, ink) = course.kind.colors();
                    p.rect_filled(slot, 5, bg);
                    p.rect_filled(box_at(slot.left(), slot.top() + 3., 3., 16.), 2, mark);
                    let label = format!("{}  {}", time(plan.start), course.name);
                    let size = if slot.width() < 116. {
                        11.
                    } else if slot.width() < 141. {
                        12.
                    } else {
                        13.
                    };
                    let mut job = egui::text::LayoutJob::simple_singleline(
                        label,
                        FontId::proportional(size),
                        ink,
                    );
                    job.wrap = egui::text::TextWrapping::truncate_at_width(
                        slot.width() - if plan.record.is_some() { 27. } else { 11. },
                    );
                    let galley = p.layout_job(job);
                    p.galley(
                        slot.left_center() + vec2(7., -galley.size().y / 2.),
                        galley,
                        ink,
                    );
                    if plan.record.is_some() {
                        let c = slot.right_center() - vec2(10., 0.);
                        p.add(Shape::line(
                            vec![c + vec2(-4., 0.), c + vec2(-1., 3.), c + vec2(4., -3.)],
                            (1.6, ink),
                        ));
                    }
                }
                if resp.clicked() {
                    self.dialog = Some(if plans.is_empty() {
                        Dialog::plan(date, &self.data)
                    } else {
                        Dialog::Day(date)
                    });
                }
                if !plans.is_empty() {
                    resp.on_hover_ui(|ui| {
                        for plan in &plans {
                            let course = self.data.course(plan.course);
                            ui.label(format!(
                                "{}  {}  ·  {}  ·  {}",
                                time(plan.start),
                                course.name,
                                self.data.gym(course.gym).name,
                                self.data.coach(plan.coach).name
                            ));
                        }
                    });
                }
            }
        }
    }

    fn chart(&mut self, ui: &mut Ui, r: Rect) {
        let p = ui.painter();
        panel(p, r);
        let values = self.data.daily_minutes(self.month);
        let total = values.iter().sum::<u32>();
        let count = self
            .data
            .in_month(self.month)
            .filter(|p| p.record.is_some())
            .count();
        p.text(
            r.min + vec2(28., 30.),
            Align2::LEFT_CENTER,
            "每日训练时长（分钟）",
            bold(18.),
            INK,
        );
        p.text(
            r.right_top() + vec2(-28., 30.),
            Align2::RIGHT_CENTER,
            format!("已完成 {count} 次    共 {total} 分钟"),
            bold(16.),
            BLUE,
        );
        if count == 0 {
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                "本月还没有记录。在「我的训练计划」中登记实际训练时长后即可查看。",
                FontId::proportional(16.),
                MUTED,
            );
            return;
        }
        let chart = Rect::from_min_max(r.min + vec2(66., 86.), r.max - vec2(38., 60.));
        let max = values
            .iter()
            .max()
            .copied()
            .unwrap_or(0)
            .max(60)
            .div_ceil(20)
            * 20;
        for i in 0..=4 {
            let y = chart.bottom() - i as f32 * chart.height() / 4.;
            line(p, pos2(chart.left(), y), pos2(chart.right(), y));
            p.text(
                pos2(chart.left() - 12., y),
                Align2::RIGHT_CENTER,
                max * i / 4,
                bold(13.),
                MUTED,
            );
        }
        let step = chart.width() / (values.len() - 1) as f32;
        let mut points = vec![];
        for (i, &v) in values.iter().enumerate() {
            let x = chart.left() + step * i as f32;
            let point = pos2(x, chart.bottom() - chart.height() * v as f32 / max as f32);
            points.push(point);
            p.text(
                pos2(x, chart.bottom() + 22.),
                Align2::CENTER_CENTER,
                i + 1,
                FontId::proportional(12.),
                MUTED,
            );
            if ui.rect_contains_pointer(Rect::from_center_size(
                pos2(x, chart.center().y),
                vec2(step, chart.height()),
            )) {
                line(p, pos2(x, chart.top()), pos2(x, chart.bottom()));
                p.text(
                    pos2(x, chart.top() - 17.),
                    Align2::CENTER_CENTER,
                    format!("{}日 · {v} 分钟", i + 1),
                    bold(13.),
                    BLUE,
                );
            }
        }
        p.add(Shape::line(points.clone(), (2.5, BLUE)));
        for point in points {
            p.circle_filled(point, 4., WHITE);
            p.circle_stroke(point, 3.6, (2., BLUE));
        }
    }

    fn list(&mut self, ui: &mut Ui, today: NaiveDate) {
        ui.horizontal(|ui| {
            ui.set_height(36.);
            if self.page == Page::Plans {
                for (status, label) in [
                    (None, "全部"),
                    (Some(false), "未完成"),
                    (Some(true), "已完成"),
                ] {
                    ui.selectable_value(&mut self.status, status, label);
                }
            }
            if self.page != Page::Gyms {
                ComboBox::from_id_salt("gym_filter")
                    .selected_text(
                        self.filter
                            .map_or("全部场馆", |id| self.data.gym(id).name.as_str()),
                    )
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.filter, None, "全部场馆");
                        for g in &self.data.gyms {
                            ui.selectable_value(&mut self.filter, Some(g.id), &g.name);
                        }
                    });
            }
        });
        ui.add_space(12.);
        let matches = |gym| self.filter.is_none_or(|id| id == gym);
        let data = &self.data;
        let mut items = Vec::new();
        match self.page {
            Page::Gyms => items.extend(data.gyms.iter().cloned().map(Item::Gym)),
            Page::Coaches => items.extend(
                data.coaches
                    .iter()
                    .filter(|c| matches(c.gym))
                    .cloned()
                    .map(Item::Coach),
            ),
            Page::Courses => items.extend(
                data.courses
                    .iter()
                    .filter(|c| matches(c.gym))
                    .cloned()
                    .map(Item::Course),
            ),
            _ => items.extend(
                data.plans
                    .iter()
                    .filter(|p| {
                        matches(data.course(p.course).gym)
                            && self.status.is_none_or(|s| p.record.is_some() == s)
                    })
                    .cloned()
                    .map(Item::Plan),
            ),
        }
        if items.is_empty() {
            ui.add_space(45.);
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(match self.page {
                        Page::Gyms => "还没有场馆，点击「新建场馆」添加。",
                        Page::Coaches | Page::Courses if data.gyms.is_empty() => {
                            "请先在「训练场馆」中添加场馆。"
                        }
                        Page::Plans if data.available_gym().is_none() => {
                            "请先为同一场馆添加教练和课程，再到日历中安排训练。"
                        }
                        _ => "当前列表为空",
                    })
                    .size(17.)
                    .color(MUTED),
                );
            });
        }
        ScrollArea::vertical()
            .id_salt(self.page.title())
            .show(ui, |ui| {
                for item in items {
                    ui.push_id(item.id(), |ui| {
                        Frame::new()
                            .fill(WHITE)
                            .stroke((1., RULE))
                            .corner_radius(11)
                            .inner_margin(16)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let (title, subtitle) = match &item {
                                        Item::Gym(g) => (
                                            g.name.clone(),
                                            format!(
                                                "{}    {} 位教练    {} 门课程",
                                                g.address,
                                                data.coaches
                                                    .iter()
                                                    .filter(|c| c.gym == g.id)
                                                    .count(),
                                                data.courses
                                                    .iter()
                                                    .filter(|c| c.gym == g.id)
                                                    .count()
                                            ),
                                        ),
                                        Item::Coach(c) => (
                                            c.name.clone(),
                                            format!("{}    {}", data.gym(c.gym).name, c.specialty),
                                        ),
                                        Item::Course(c) => (
                                            c.name.clone(),
                                            format!(
                                                "{}    {}   ·   {} 分钟    {}",
                                                data.gym(c.gym).name,
                                                c.kind.label(),
                                                c.duration,
                                                c.description
                                            ),
                                        ),
                                        Item::Plan(p) => {
                                            let c = data.course(p.course);
                                            let status = if let Some(r) = &p.record {
                                                format!("已完成 {} 分钟", r.minutes)
                                            } else if p.date < today {
                                                "未完成".into()
                                            } else {
                                                "待训练".into()
                                            };
                                            (
                                                format!(
                                                    "{}    {} – {}    {}    {}",
                                                    p.date,
                                                    time(p.start),
                                                    time(p.start + p.duration),
                                                    c.name,
                                                    status
                                                ),
                                                format!(
                                                    "{}    {}    {}",
                                                    data.gym(c.gym).name,
                                                    data.coach(p.coach).name,
                                                    p.notes
                                                ),
                                            )
                                        }
                                    };
                                    ui.vertical(|ui| {
                                        ui.set_width(ui.available_width() - 224.);
                                        ui.label(RichText::new(title).font(bold(17.)));
                                        ui.label(RichText::new(subtitle).color(MUTED));
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui.button(" 编辑 ").clicked() {
                                            self.dialog = Some(Dialog::edit(item, data));
                                            return;
                                        }
                                        if let Item::Plan(plan) = &item
                                            && plan.date <= today
                                            && ui
                                                .add(primary(if plan.record.is_some() {
                                                    "查看记录"
                                                } else {
                                                    "登记训练"
                                                }))
                                                .clicked()
                                        {
                                            self.dialog = Some(Dialog::log(plan));
                                        }
                                    });
                                });
                            });
                    });
                }
            });
    }
}

fn panel(p: &Painter, r: Rect) {
    p.rect(r, 12, WHITE, (1., RULE), StrokeKind::Inside);
}

#[cfg(test)]
#[test]
fn calendar_to_record() {
    let dir = std::env::temp_dir().join(format!(
        "cf-ui-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    let today = Local::now().date_naive();
    let (store, _) = Store::open_in(dir.clone()).unwrap();
    let mut data = Schedule::example(month(today), today);
    data.plans.clear();
    let mut board = Board {
        store: Ok(store),
        month: month(today),
        data,
        page: Page::Calendar,
        filter: None,
        status: None,
        dialog: None,
        error: String::new(),
    };
    let ctx = Context::default();
    configure(&ctx);
    let mut frame = |events| {
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 820.))),
                events,
                ..Default::default()
            },
            |ui| board.show(ui.ctx()),
        );
        output.textures_delta.clear();
        output
    };
    for label in [
        "＋ 新建计划",
        "保存",
        "我的训练计划",
        "未完成",
        "登记训练",
        "保存记录",
        "训练曲线",
    ] {
        // Let the modal size and fade in before locating its controls.
        for _ in 0..14 {
            let _ = frame(vec![]);
        }
        let out = frame(vec![]);
        let target = out
            .shapes
            .iter()
            .find_map(|s| {
                if let Shape::Text(t) = &s.shape
                    && t.galley.text().trim() == label
                {
                    return Some(t.pos + t.galley.size() / 2.);
                }
                None
            })
            .unwrap_or_else(|| panic!("找不到控件 {label}"));
        for pressed in [true, false] {
            let _ = frame(vec![
                Event::PointerMoved(target),
                Event::PointerButton {
                    pos: target,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::default(),
                },
            ]);
        }
    }
    let _ = frame(vec![]);
    assert!(board.page == Page::Chart);
    assert!(board.dialog.is_none());
    assert!(
        board
            .data
            .plans
            .iter()
            .any(|p| p.date == today && p.record.is_some())
    );
    assert_eq!(board.data.daily_minutes(today)[today.day0() as usize], 60);
    drop(board);
    std::fs::remove_dir_all(dir).unwrap();
}
