use crate::schedule::Id;
use crate::{
    editor::{Action, Dialog, danger, primary},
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

const DRIVING_COLORS: (Color32, Color32, Color32) = (
    Color32::from_rgb(219, 245, 252),
    Color32::from_rgb(11, 154, 196),
    Color32::from_rgb(7, 85, 118),
);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter {
    All,
    Gym(Id),
    Driving,
}

impl Filter {
    fn gym(self) -> Option<Id> {
        if let Self::Gym(id) = self {
            Some(id)
        } else {
            None
        }
    }
}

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
    DrivingChart,
    Gyms,
    Coaches,
    Courses,
}

impl Page {
    fn title(self) -> &'static str {
        match self {
            Self::Calendar => "计划日历",
            Self::Plans => "我的计划",
            Self::Chart => "训练曲线",
            Self::DrivingChart => "学车曲线",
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
            Self::DrivingChart => {
                p.circle_stroke(c, 9.5, stroke);
                p.circle_stroke(c, 2.5, stroke);
                path(&[(-9., -2.), (-3., -1.), (3., -1.), (9., -2.)]);
                path(&[(0., 2.), (0., 9.)]);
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

struct ListState {
    page: usize,
    size: usize,
    selected: std::collections::HashSet<Id>,
    scroll_top: bool,
}

impl Default for ListState {
    fn default() -> Self {
        Self {
            page: 1,
            size: 10,
            selected: Default::default(),
            scroll_top: true,
        }
    }
}

impl ListState {
    fn reset(&mut self) {
        self.page = 1;
        self.selected.clear();
        self.scroll_top = true;
    }

    fn range(&mut self, total: usize) -> std::ops::Range<usize> {
        let page = self.page.clamp(1, total.div_ceil(self.size).max(1));
        if self.page != page {
            self.page = page;
            self.scroll_top = true;
        }
        let start = (self.page - 1) * self.size;
        start..total.min(start + self.size)
    }

    fn toolbar(&mut self, ui: &mut Ui, ids: &[Id], visible: &[Id]) -> bool {
        let mut delete = false;
        ui.horizontal(|ui| {
            let mut checked = visible.iter().all(|id| self.selected.contains(id));
            let partial = !checked && visible.iter().any(|id| self.selected.contains(id));
            if ui
                .add(Checkbox::new(&mut checked, "全选本页").indeterminate(partial))
                .changed()
            {
                for &id in visible {
                    self.select(id, checked);
                }
            }
            if ids.len() > visible.len()
                && ui.button(format!("全选匹配的 {} 项", ids.len())).clicked()
            {
                self.selected.extend(ids);
            }
            ui.label(RichText::new(format!("已选 {} 项", self.selected.len())).color(MUTED));
            if !self.selected.is_empty() && ui.button("清空选择").clicked() {
                self.selected.clear();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_enabled_ui(!self.selected.is_empty(), |ui| {
                    delete = danger(ui, "批量删除");
                });
            });
        });
        delete
    }

    fn select(&mut self, id: Id, checked: bool) {
        if checked {
            self.selected.insert(id);
        } else {
            self.selected.remove(&id);
        }
    }

    fn pager(&mut self, ui: &mut Ui, total: usize, range: std::ops::Range<usize>) {
        let previous = self.page;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "第 {}–{} 项，共 {} 项",
                    range.start + 1,
                    range.end,
                    total
                ))
                .color(MUTED),
            );
            let size = self.size;
            ComboBox::from_id_salt("page_size")
                .width(104.)
                .selected_text(format!("每页 {} 项", size))
                .show_ui(ui, |ui| {
                    for n in [10, 20, 50] {
                        ui.selectable_value(&mut self.size, n, format!("每页 {n} 项"));
                    }
                });
            if size != self.size {
                self.page = range.start / self.size + 1;
                self.scroll_top = true;
            }
            let pages = total.div_ceil(self.size);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add_enabled(self.page < pages, Button::new("下一页"))
                    .clicked()
                {
                    self.page += 1;
                }
                ComboBox::from_id_salt("page_number")
                    .width(124.)
                    .selected_text(format!("第 {} / {} 页", self.page, pages))
                    .show_ui(ui, |ui| {
                        for n in 1..=pages {
                            ui.selectable_value(&mut self.page, n, format!("第 {n} 页"));
                        }
                    });
                if ui
                    .add_enabled(self.page > 1, Button::new("上一页"))
                    .clicked()
                {
                    self.page -= 1;
                }
            });
        });
        self.scroll_top |= previous != self.page;
    }
}

#[derive(Resource)]
pub struct Board {
    month: NaiveDate,
    data: Schedule,
    store: Result<Store, String>,
    page: Page,
    list_state: ListState,
    filter: Filter,
    driving_subject: Option<String>,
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
            list_state: ListState::default(),
            filter: Filter::All,
            driving_subject: None,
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
                    Page::Calendar | Page::Chart | Page::DrivingChart => {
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
                        if let Dialog::Log(id, Some(_)) = &dialog {
                            let plan = data.plan(*id);
                            self.month = month(plan.date);
                            if plan.driving() {
                                self.driving_subject = None;
                            }
                        }
                        self.data = data;
                        if matches!(
                            dialog,
                            Dialog::BatchDelete(_) | Dialog::Edit { deleting: true, .. }
                        ) {
                            self.list_state.selected.clear();
                        } else {
                            self.list_state.reset();
                            self.filter = Filter::All;
                            self.status = None;
                        }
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
            Page::DrivingChart,
            Page::Gyms,
            Page::Coaches,
            Page::Courses,
        ]
        .into_iter()
        .enumerate()
        {
            let y = 100. + i as f32 * 53. + if i >= 4 { 55. } else { 0. };
            let r = box_at(13., y, width - 26., 45.);
            let resp = ui
                .interact(r, ui.id().with(page.title()), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if resp.clicked() && self.page != page {
                self.list_state.reset();
                self.page = page;
                self.filter = Filter::All;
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
        line(&p, pos2(24., 324.), pos2(width - 24., 324.));
        p.text(
            pos2(28., 347.),
            Align2::LEFT_CENTER,
            "场馆资料",
            FontId::proportional(13.),
            MUTED,
        );
        p.text(
            pos2(24., bottom - 32.),
            Align2::LEFT_CENTER,
            "CrossFit  /  学车",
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
                let date = if self.page == Page::Plans || self.month == month(today) {
                    today
                } else {
                    self.month
                };
                if matches!(target, Page::Plans | Page::Calendar)
                    && ui.add_sized([116., 42.], primary("＋ 学车")).clicked()
                {
                    self.dialog = Some(Dialog::driving(date, &self.data));
                }
                if target == Page::DrivingChart {
                    self.subject_picker(ui);
                    return;
                }
                if target == Page::Chart {
                    return;
                }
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
                }
                let label = match target {
                    Page::Gyms => "＋ 新建场馆",
                    Page::Coaches => "＋ 新建教练",
                    Page::Courses => "＋ 新建课程",
                    _ => "＋ 新建计划",
                };
                if ui.add_sized([126., 42.], primary(label)).clicked() {
                    let gym = self
                        .filter
                        .gym()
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
                        _ => Dialog::plan(date, &self.data),
                    });
                }
                if self.data.gyms.is_empty()
                    && self.data.plans.is_empty()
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
                    ui.label(
                        RichText::new("学车")
                            .size(if small { 12. } else { 14. })
                            .color(MUTED),
                    );
                    let (dot, _) = ui.allocate_exact_size(vec2(10., 10.), Sense::hover());
                    ui.painter()
                        .circle_filled(dot.center(), 4.5, DRIVING_COLORS.1);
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
                    let (bg, mark, ink) = match plan.activity {
                        Activity::Workout { course, .. } => self.data.course(course).kind.colors(),
                        Activity::Lesson { .. } => DRIVING_COLORS,
                    };
                    p.rect_filled(slot, 5, bg);
                    p.rect_filled(box_at(slot.left(), slot.top() + 3., 3., 16.), 2, mark);
                    let label = format!("{}  {}", time(plan.start), plan.title(&self.data));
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
                    self.dialog = Some(Dialog::Day(date));
                }
                if !plans.is_empty() {
                    resp.on_hover_ui(|ui| {
                        for plan in &plans {
                            ui.label(format!(
                                "{}   {}",
                                plan.summary(&self.data),
                                plan.details(&self.data)
                            ));
                            if !plan.notes.is_empty() {
                                ui.label(&plan.notes);
                            }
                        }
                    });
                }
            }
        }
    }

    fn subject_picker(&mut self, ui: &mut Ui) {
        let subjects: std::collections::BTreeSet<_> = self
            .data
            .plans
            .iter()
            .filter(|p| p.driving() && p.record.is_some())
            .map(|p| p.title(&self.data).trim())
            .collect();
        if self
            .driving_subject
            .as_deref()
            .is_some_and(|s| !subjects.contains(s))
        {
            self.driving_subject = None;
        }
        if !subjects.is_empty() {
            ComboBox::from_id_salt("driving_subject")
                .width(180.)
                .selected_text(self.driving_subject.as_deref().unwrap_or("全部科目"))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.driving_subject, None, "全部科目");
                    for subject in subjects {
                        ui.selectable_value(
                            &mut self.driving_subject,
                            Some(subject.to_owned()),
                            subject,
                        );
                    }
                });
        }
    }

    fn chart(&self, ui: &mut Ui, r: Rect) {
        let p = ui.painter().clone();
        panel(&p, r);
        let driving = self.page == Page::DrivingChart;
        let accent = if driving { DRIVING_COLORS.1 } else { BLUE };
        let series = self
            .data
            .month_chart(self.month, driving, self.driving_subject.as_deref());
        let values = &series.minutes;
        let total = values.iter().sum::<u32>();
        let count = series.sessions.iter().map(Vec::len).sum::<usize>();
        p.text(
            r.min + vec2(28., 30.),
            Align2::LEFT_CENTER,
            if driving {
                "每日学车时长（分钟）"
            } else {
                "每日训练时长（分钟）"
            },
            bold(18.),
            INK,
        );
        p.text(
            r.right_top() + vec2(-28., 30.),
            Align2::RIGHT_CENTER,
            format!("已完成 {count} 次    共 {total} 分钟"),
            bold(16.),
            accent,
        );
        if count == 0 {
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                if driving {
                    "本月没有匹配的学车记录。请在「我的计划」中点「登记学车」，保存实际时长。"
                } else {
                    "本月暂无训练记录，请在「我的计划」中登记实际时长。"
                },
                FontId::proportional(16.),
                MUTED,
            );
            return;
        }
        if driving {
            p.text(
                r.center_bottom() - vec2(0., 21.),
                Align2::CENTER_CENTER,
                "悬停在有记录的日期上，查看练习科目和教练反馈",
                FontId::proportional(13.),
                MUTED,
            );
        }
        let chart = Rect::from_min_max(
            r.min + vec2(66., 86.),
            r.max - vec2(38., if driving { 76. } else { 60. }),
        );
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
            line(&p, pos2(chart.left(), y), pos2(chart.right(), y));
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
            if driving && v > 0 {
                let stripe = Rect::from_center_size(
                    pos2(x, chart.center().y + 12.),
                    vec2(step, chart.height() + 40.),
                );
                ui.interact(stripe, ui.id().with(("driving_day", i)), Sense::hover())
                    .on_hover_ui_at_pointer(|ui| {
                        ui.set_max_width(330.);
                        ui.strong(format!("{}月{}日 · {} 分钟", self.month.month(), i + 1, v));
                        for (plan, record) in &series.sessions[i] {
                            ui.separator();
                            ui.label(format!(
                                "{}  {}  ·  {} 分钟",
                                time(plan.start),
                                plan.title(&self.data),
                                record.minutes
                            ));
                            if !record.result.trim().is_empty() {
                                ui.label(&record.result);
                            }
                        }
                    });
            }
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
                line(&p, pos2(x, chart.top()), pos2(x, chart.bottom()));
                p.text(
                    pos2(x, chart.top() - 17.),
                    Align2::CENTER_CENTER,
                    format!("{}日 · {v} 分钟", i + 1),
                    bold(13.),
                    accent,
                );
            }
        }
        p.add(Shape::line(points.clone(), (2.5, accent)));
        for point in points {
            p.circle_filled(point, 4., WHITE);
            p.circle_stroke(point, 3.6, (2., accent));
        }
    }

    fn list(&mut self, ui: &mut Ui, today: NaiveDate) {
        let old_filters = (self.filter, self.status);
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
                    .selected_text(match self.filter {
                        Filter::All if self.page == Page::Plans => "全部安排",
                        Filter::All => "全部场馆",
                        Filter::Driving => "学车",
                        Filter::Gym(id) => self.data.gym(id).name.as_str(),
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.filter,
                            Filter::All,
                            if self.page == Page::Plans {
                                "全部安排"
                            } else {
                                "全部场馆"
                            },
                        );
                        if self.page == Page::Plans {
                            ui.selectable_value(&mut self.filter, Filter::Driving, "学车");
                        }
                        for g in &self.data.gyms {
                            ui.selectable_value(&mut self.filter, Filter::Gym(g.id), &g.name);
                        }
                    });
            }
        });
        ui.add_space(12.);
        if old_filters != (self.filter, self.status) {
            self.list_state.reset();
        }
        let matches = |gym| self.filter.gym().is_none_or(|id| id == gym);
        let data = &self.data;
        // Keep lightweight row positions for paging and stable IDs for cross-page selection.
        let (indices, ids): (Vec<usize>, Vec<Id>) = match self.page {
            Page::Gyms => data.gyms.iter().enumerate().map(|(i, g)| (i, g.id)).unzip(),
            Page::Coaches => data
                .coaches
                .iter()
                .enumerate()
                .filter(|(_, c)| matches(c.gym))
                .map(|(i, c)| (i, c.id))
                .unzip(),
            Page::Courses => data
                .courses
                .iter()
                .enumerate()
                .filter(|(_, c)| matches(c.gym))
                .map(|(i, c)| (i, c.id))
                .unzip(),
            Page::Plans => data
                .plans
                .iter()
                .enumerate()
                .filter(|(_, p)| {
                    (match p.activity {
                        Activity::Lesson { .. } => !matches!(self.filter, Filter::Gym(_)),
                        Activity::Workout { course, .. } => {
                            self.filter != Filter::Driving && matches(data.course(course).gym)
                        }
                    }) && self.status.is_none_or(|s| p.record.is_some() == s)
                })
                .map(|(i, p)| (i, p.id))
                .unzip(),
            _ => unreachable!(),
        };
        let total = ids.len();
        if total == 0 {
            ui.add_space(45.);
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(match self.page {
                        Page::Gyms => "还没有场馆，点击「新建场馆」添加。",
                        Page::Coaches | Page::Courses if data.gyms.is_empty() => {
                            "请先在「训练场馆」中添加场馆。"
                        }
                        Page::Plans if data.available_gym().is_none() => {
                            "点击「＋ 学车」直接安排学车，或先添加场馆、教练和课程来排训练。"
                        }
                        _ => "当前列表为空",
                    })
                    .size(17.)
                    .color(MUTED),
                );
            });
            return;
        }
        let page = self.page;
        let row = |index: usize| match page {
            Page::Gyms => Item::Gym(data.gyms[index].clone()),
            Page::Coaches => Item::Coach(data.coaches[index].clone()),
            Page::Courses => Item::Course(data.courses[index].clone()),
            Page::Plans => Item::Plan(data.plans[index].clone()),
            _ => unreachable!(),
        };
        let range = self.list_state.range(total);
        if self.list_state.toolbar(ui, &ids, &ids[range.clone()]) {
            let selection = indices
                .iter()
                .zip(&ids)
                .filter(|(_, id)| self.list_state.selected.contains(id))
                .map(|(&index, _)| row(index))
                .collect();
            self.dialog = Some(Dialog::BatchDelete(selection));
        }
        ui.add_space(4.);
        let mut scroll = ScrollArea::vertical()
            .id_salt(self.page.title())
            .auto_shrink([false, false])
            .max_height(ui.available_height() - 56.);
        if std::mem::take(&mut self.list_state.scroll_top) {
            scroll = scroll.vertical_scroll_offset(0.);
        }
        scroll.show(ui, |ui| {
            for &index in &indices[range.clone()] {
                let item = row(index);
                ui.push_id(item.id(), |ui| {
                    Frame::new()
                        .fill(WHITE)
                        .stroke((1., RULE))
                        .corner_radius(11)
                        .inner_margin(16)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let mut checked = self.list_state.selected.contains(&item.id());
                                if ui.checkbox(&mut checked, "").changed() {
                                    self.list_state.select(item.id(), checked);
                                }
                                let (title, subtitle) = match &item {
                                    Item::Gym(g) => (
                                        g.name.clone(),
                                        format!(
                                            "{}    {} 位教练    {} 门课程",
                                            g.address,
                                            data.coaches.iter().filter(|c| c.gym == g.id).count(),
                                            data.courses.iter().filter(|c| c.gym == g.id).count()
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
                                        let status = if let Some(r) = &p.record {
                                            format!("已完成 {} 分钟", r.minutes)
                                        } else if p.date < today {
                                            "未完成".into()
                                        } else {
                                            "待完成".into()
                                        };
                                        (
                                            format!("{}    {}", p.summary(data), status),
                                            [
                                                p.details(data),
                                                p.notes.clone(),
                                                p.record
                                                    .as_ref()
                                                    .map(|r| r.result.clone())
                                                    .unwrap_or_default(),
                                            ]
                                            .into_iter()
                                            .filter(|s| !s.trim().is_empty())
                                            .collect::<Vec<_>>()
                                            .join("    "),
                                        )
                                    }
                                };
                                ui.vertical(|ui| {
                                    ui.set_width(ui.available_width() - 250.);
                                    ui.label(RichText::new(title).font(bold(17.)));
                                    ui.label(RichText::new(subtitle).color(MUTED));
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if danger(ui, "删除") {
                                        self.dialog = Some(Dialog::delete(item, data));
                                        return;
                                    }
                                    if ui.button(" 编辑 ").clicked() {
                                        self.dialog = Some(Dialog::edit(item, data));
                                        return;
                                    }
                                    if let Item::Plan(plan) = &item
                                        && plan.date <= today
                                        && ui
                                            .add(primary(if plan.record.is_some() {
                                                "查看记录"
                                            } else if plan.driving() {
                                                "登记学车"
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
        ui.add_space(6.);
        self.list_state.pager(ui, total, range);
    }
}

fn panel(p: &Painter, r: Rect) {
    p.rect(r, 12, WHITE, (1., RULE), StrokeKind::Inside);
}

#[cfg(test)]
#[test]
fn calendar_to_record() {
    let (page, _, data) = click_through(
        true,
        &[
            "＋ 新建计划",
            "保存",
            "我的计划",
            "未完成",
            "登记训练",
            "保存记录",
            "训练曲线",
        ],
    );
    assert!(page == Page::Chart);
    let today = Local::now().date_naive();
    assert_eq!(
        data.month_chart(today, false, None).minutes[today.day0() as usize],
        60
    );
}

#[cfg(test)]
#[test]
fn driving_without_gym_and_confirmed_deletion() {
    let (page, _, data) = click_through(
        false,
        &[
            "＋ 学车",
            "科目三",
            "保存",
            "我的计划",
            "登记学车",
            "保存记录",
            "删除",
            "取消",
            "学车曲线",
        ],
    );
    assert!(page == Page::DrivingChart);
    let today = Local::now().date_naive();
    let p = &data.plans[0];
    assert_eq!(p.title(&data), "科目三");
    assert_eq!(
        data.month_chart(today, true, None).minutes[today.day0() as usize],
        60
    );
    assert_eq!(
        data.month_chart(today, false, None).minutes[today.day0() as usize],
        0
    );

    let (_, _, reset) = click_through(
        false,
        &[
            "＋ 学车",
            "保存",
            "我的计划",
            "登记学车",
            "保存记录",
            "查看记录",
            "删除记录",
            "确认删除记录",
        ],
    );
    assert_eq!(reset.plans.len(), 1);
    assert!(reset.plans[0].record.is_none());

    let (_, _, empty) = click_through(false, &["＋ 学车", "保存", "我的计划", "删除", "确认删除"]);
    assert!(empty.plans.is_empty());
}

#[cfg(test)]
#[test]
fn driving_chart_filters_logged_lessons_and_preserves_workout_totals() {
    let today = Local::now().date_naive();
    let mut data = Schedule::example(month(today), today);
    data.plans.clear();
    for (i, (subject, minutes)) in [
        ("科目二", Some(25)),
        ("科目三", Some(40)),
        ("科目二", Some(35)),
        ("科目二", None),
        ("", Some(50)),
    ]
    .into_iter()
    .enumerate()
    {
        let activity = if subject.is_empty() {
            Activity::Workout {
                course: 1,
                coach: 1,
            }
        } else {
            Activity::Lesson {
                driving: Driving {
                    subject: subject.into(),
                    location: String::new(),
                    instructor: String::new(),
                },
            }
        };
        let plan = Plan {
            id: 0,
            date: today,
            activity,
            start: 480 + 60 * i as u16,
            duration: 60,
            notes: String::new(),
            record: minutes.map(|minutes| Record {
                minutes,
                result: "侧方停车".into(),
            }),
        };
        data = data.changed(&Item::Plan(plan), false, today).unwrap();
    }
    let (page, subject, loaded) = click_list(data, &["学车曲线", "全部科目", "科目二"]);
    assert!(page == Page::DrivingChart);
    assert_eq!(subject.as_deref(), Some("科目二"));
    let index = today.day0() as usize;
    let selected = loaded.month_chart(today, true, subject.as_deref());
    assert_eq!(selected.sessions[index].len(), 2);
    assert_eq!(selected.minutes[index], 60);
    assert_eq!(loaded.month_chart(today, true, None).minutes[index], 100);
    assert_eq!(
        loaded.month_chart(today, false, subject.as_deref()).minutes[index],
        50
    );
}

#[cfg(test)]
#[test]
fn delete_across_pages_keeps_unselected_rows() {
    let data = Schedule {
        gyms: (1..=22)
            .map(|id| Gym {
                id,
                name: format!("场馆 {id}"),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    };
    let (_, _, saved) = click_list(
        data,
        &[
            "训练场馆",
            "全选本页",
            "下一页",
            "下一页",
            "全选本页",
            "批量删除",
            "取消",
            "批量删除",
            "确认批量删除",
        ],
    );
    assert_eq!(
        saved.gyms.iter().map(|g| g.id).collect::<Vec<_>>(),
        (11..=20).collect::<Vec<_>>()
    );
}

#[cfg(test)]
#[test]
fn filter_change_clears_selection_and_deletes_only_matching_plans() {
    let today = Local::now().date_naive();
    let mut data = Schedule::example(month(today), today);
    for (i, p) in data.plans.iter_mut().enumerate() {
        p.record = (i % 2 == 0).then(|| Record {
            minutes: 45,
            result: String::new(),
        });
    }
    let remaining = data.plans.iter().filter(|p| p.record.is_some()).count();
    let (_, _, saved) = click_list(
        data,
        &[
            "我的计划",
            "全选本页",
            "未完成",
            "全选本页",
            "批量删除",
            "确认批量删除",
        ],
    );
    assert_eq!(saved.plans.len(), remaining);
    assert!(saved.plans.iter().all(|p| p.record.is_some()));
}

#[cfg(test)]
#[test]
fn page_size_and_jump_preserve_selection_and_protect_referenced_rows() {
    let mut data = Schedule {
        gyms: (1..=25)
            .map(|id| Gym {
                id,
                name: format!("训练馆 {id}"),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    };
    data.coaches.push(Coach {
        id: 1,
        gym: 25,
        name: "陈教练".into(),
        ..Default::default()
    });
    let (_, _, saved) = click_list(
        data,
        &[
            "训练场馆",
            "全选本页",
            "每页 10 项",
            "每页 20 项",
            "第 1 / 2 页",
            "第 2 页",
            "全选本页",
            "批量删除",
            "返回列表",
            "清空选择",
            "上一页",
            "全选本页",
            "批量删除",
            "确认批量删除",
        ],
    );
    assert_eq!(
        saved.gyms.iter().map(|g| g.id).collect::<Vec<_>>(),
        (21..=25).collect::<Vec<_>>()
    );
    assert_eq!(saved.coaches[0].gym, 25);
}

#[cfg(test)]
#[test]
fn select_all_removes_both_driving_and_workouts_without_deleting_gym_data() {
    let today = Local::now().date_naive();
    let mut data = Schedule::example(month(today), today);
    data.plans.truncate(10);
    let mut driving = data.plans[0].clone();
    driving.id = 0;
    driving.start += driving.duration;
    driving.activity = Activity::Lesson {
        driving: Driving {
            subject: "科目三".into(),
            instructor: String::new(),
            location: String::new(),
        },
    };
    let data = data.changed(&Item::Plan(driving), false, today).unwrap();
    let (_, _, after) = click_list(
        data,
        &["我的计划", "全选匹配的 11 项", "批量删除", "确认批量删除"],
    );
    assert!(after.plans.is_empty());
    assert_eq!(after.gyms.len(), 2);
    assert_eq!(after.courses.len(), 5);
    assert_eq!(after.coaches.len(), 3);
}

#[cfg(test)]
fn click_through(with_gym: bool, buttons: &[&str]) -> (Page, Option<String>, Schedule) {
    let today = Local::now().date_naive();
    let mut data = if with_gym {
        Schedule::example(month(today), today)
    } else {
        Schedule::default()
    };
    data.plans.clear();
    click_list(data, buttons)
}

#[cfg(test)]
fn click_list(data: Schedule, buttons: &[&str]) -> (Page, Option<String>, Schedule) {
    let dir = std::env::temp_dir().join(format!(
        "cf-ui-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    let today = Local::now().date_naive();
    let (store, _) = Store::open_in(dir.clone()).unwrap();
    store.save(&data).unwrap();
    let mut board = Board {
        store: Ok(store),
        month: month(today),
        data,
        page: Page::Calendar,
        list_state: ListState::default(),
        filter: Filter::All,
        driving_subject: None,
        status: None,
        dialog: None,
        error: String::new(),
    };
    let ctx = Context::default();
    configure(&ctx);
    let window = vec2(960., 640.);
    let mut frame = |events| {
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, window)),
                events,
                ..Default::default()
            },
            |ui| board.show(ui.ctx()),
        );
        output.textures_delta.clear();
        output
    };
    for &label in buttons {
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
        assert!(
            Rect::from_min_size(Pos2::ZERO, window).contains(target),
            "{label} 超出视口 {target:?}"
        );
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
    assert!(board.dialog.is_none(), "{}", board.error);
    drop(board.store);
    let (store, loaded) = Store::open_in(dir.clone()).unwrap();
    assert_eq!(loaded.plans.len(), board.data.plans.len());
    assert_eq!(loaded.gyms.len(), board.data.gyms.len());
    drop(store);
    std::fs::remove_dir_all(dir).unwrap();
    (board.page, board.driving_subject, loaded)
}
