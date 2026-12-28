//! Dither Void UI primitives: 8px geometry, black void surfaces, white type, clear hierarchy.

use rune::{
    Align, Autocapitalize, Autofill, Color, El, EnterKeyHint, Haptic, Icon, LoopSpec, ScrollPhase,
    ScrollPos, ScrollSpec, SpringPair, Transition, Tx, col, el, icon, row, text,
};

use crate::icons;
use crate::state::{State, Tab, Toast, ToastKind};
use crate::theme::*;

const PULL_TRIGGER: f32 = 40.0;

#[derive(Clone, Copy, Debug)]
pub struct Insets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
    pub keyboard: f32,
}

pub(crate) fn slug(label: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in label.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

pub fn enter_transition() -> Transition {
    Transition::asymmetric(
        Transition::offset(0.0, 10.0).combined(Transition::opacity()),
        Transition::opacity(),
    )
    .springs(SpringPair::new(MOTION, MOTION_FAST))
}

pub fn sheet_transition() -> Transition {
    Transition::offset(0.0, 24.0)
        .combined(Transition::opacity())
        .springs(SpringPair::new(MOTION, MOTION_FAST))
}

pub fn toast_transition() -> Transition {
    Transition::offset(0.0, 8.0)
        .combined(Transition::opacity())
        .springs(SpringPair::new(MOTION_FAST, MOTION_FAST))
}

pub fn screen_root(_ui: &Ui, key: impl rune::IntoMemoKey, child: El) -> El {
    el().key(key).w_full().h_full().child(child)
}

pub fn page(_ui: &Ui, top: El, body: El) -> El {
    col().w_full().h_full().child(top).child(body)
}

pub fn top_bar(
    ui: &Ui,
    insets: Insets,
    title: impl Into<String>,
    back: bool,
    trailing: Option<El>,
) -> El {
    let mut bar = row()
        .key("top-bar")
        .w_full()
        .h(TOP_BAR + insets.top)
        .pt(insets.top)
        .pl(insets.left + S2)
        .pr(insets.right + S2)
        .center_y()
        .gap(S1);
    if back {
        bar = bar.child(icon_button(ui, &icons::CHEVRON_LEFT, "Back", |s, tx| {
            if s.go_back() {
                tx.haptic(Haptic::Selection);
            }
        }).key("back"));
    } else {
        bar = bar.child(el().w(S2));
    }
    bar = bar.child(
        text(title.into())
            .font(ui.ty.section())
            .color(ui.p.text)
            .grow(1.0)
            .min_w(0.0)
            .truncate(),
    );
    if let Some(t) = trailing {
        bar = bar.child(t);
    }
    bar
}

pub fn icon_button(
    ui: &Ui,
    ic: &'static Icon,
    label: &str,
    handler: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    el()
        .size(HIT, HIT)
        .center()
        .radius(R_MD)
        .fill(Color::TRANSPARENT)
        .hover_fill(ui.p.surface2)
        .press_fill(ui.p.surface3)
        .press_scale(0.96)
        .hit_slop(ui.slop(2.0))
        .focusable(true)
        .role("button")
        .label(label)
        .key(format!("icon-{}", slug(label)))
        .on_press(handler)
        .child(icon(ic, 20.0).color(ui.p.text2))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub fn button(
    ui: &Ui,
    label: &str,
    kind: ButtonKind,
    handler: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let (fill, fg, hover, pressed, border) = match kind {
        ButtonKind::Primary => (
            ui.p.accent,
            ui.p.on_accent,
            ui.p.accent_pressed,
            ui.p.accent_pressed,
            None,
        ),
        ButtonKind::Secondary => (
            ui.p.surface2,
            ui.p.text,
            ui.p.surface3,
            ui.p.surface3,
            Some(ui.border()),
        ),
        ButtonKind::Ghost => (
            Color::TRANSPARENT,
            ui.p.text,
            ui.p.surface2,
            ui.p.surface3,
            None,
        ),
        ButtonKind::Danger => (
            ui.p.danger,
            ui.p.on_accent,
            ui.p.danger,
            ui.p.danger,
            None,
        ),
    };
    let mut b = row()
        .h(CONTROL)
        .min_w(HIT)
        .px(S4)
        .radius(R_MD)
        .center()
        .gap(S2)
        .fill(fill)
        .hover_fill(hover)
        .press_fill(pressed)
        .press_scale(0.98)
        .hit_slop(ui.slop(2.0))
        .focusable(true)
        .role("button")
        .label(label)
        .key(format!("btn-{}", slug(label)))
        .on_press(handler);
    if let Some(c) = border {
        b = b.border(BORDER, c);
    }
    if !matches!(kind, ButtonKind::Ghost) {
        b = b.shadow(2.0, 8.0, ui.p.shadow);
    }
    b.child(text(label).font(ui.ty.button()).color(fg).truncate())
}

pub fn link_button(
    ui: &Ui,
    label: &str,
    handler: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    row()
        .h(32.0)
        .px(S2)
        .radius(R_SM)
        .center()
        .fill(Color::TRANSPARENT)
        .hover_fill(ui.p.surface2)
        .press_fill(ui.p.surface3)
        .press_scale(0.97)
        .hit_slop(ui.slop(4.0))
        .focusable(true)
        .role("button")
        .label(label)
        .key(format!("link-{}", slug(label)))
        .on_press(handler)
        .child(text(label).font(ui.ty.button()).color(ui.accent_text()).truncate())
}

pub fn pill(ui: &Ui, label: &str, fg: Color, bg: Color) -> El {
    row()
        .w_fit()
        .h(24.0)
        .max_w(190.0)
        .px(S2)
        .radius(R_MD)
        .fill(bg)
        .center()
        .child(text(label).font(ui.ty.caption_medium()).color(fg).truncate())
}

pub fn status_pill(ui: &Ui, label: &str, color: Color) -> El {
    pill(ui, label, color, ui.p.surface2).border(BORDER, ui.border())
}

pub fn tag_pill(ui: &Ui, label: &str) -> El {
    pill(ui, label, ui.text2(), ui.p.surface2)
}

pub fn card(ui: &Ui, child: El) -> El {
    col()
        .w_full()
        .fill(ui.p.surface)
        .radius(R_LG)
        .border(BORDER, ui.border())
        .shadow(SHADOW_Y, SHADOW_BLUR, ui.p.shadow)
        .clip_rounded(R_LG)
        .padding(S4)
        .gap(S3)
        .child(child)
}

pub fn card_tap(
    ui: &Ui,
    label: impl Into<String>,
    handler: impl Fn(&mut State, &mut Tx) + 'static,
    child: El,
) -> El {
    let label: String = label.into();
    card(ui, child)
        .hover_fill(ui.p.surface2)
        .press_fill(ui.p.surface3)
        .press_scale(0.99)
        .focusable(true)
        .role("button")
        .key(format!("card-{}", slug(&label)))
        .label(label)
        .on_press(handler)
}

pub fn spacer() -> El {
    el().grow(1.0).min_w(0.0)
}

pub fn section_label(ui: &Ui, label: &str) -> El {
    text(label.to_uppercase())
        .font(ui.ty.label())
        .color(ui.text3())
}

pub fn section_header(ui: &Ui, title: &str, action: Option<El>) -> El {
    row()
        .w_full()
        .center_y()
        .justify_between()
        .gap(S3)
        .child(
            text(title)
                .font(ui.ty.section())
                .color(ui.p.text)
                .grow(1.0)
                .min_w(0.0)
                .truncate(),
        )
        .children(action)
}

pub fn divider(ui: &Ui) -> El {
    el().w_full().h(1.0).fill(ui.border())
}

pub fn list_card(ui: &Ui, rows: Vec<El>) -> El {
    let mut col = col()
        .w_full()
        .fill(ui.p.surface)
        .radius(R_LG)
        .border(BORDER, ui.border())
        .shadow(SHADOW_Y, SHADOW_BLUR, ui.p.shadow)
        .clip_rounded(R_LG);
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            col = col.child(divider(ui));
        }
        col = col.child(r);
    }
    col
}

pub fn avatar(ui: &Ui, initials: &str, size: f32) -> El {
    el()
        .size(size, size)
        .radius(R_MD)
        .fill(ui.p.surface3)
        .center()
        .child(text(initials).font(ui.ty.caption_medium()).color(ui.p.text))
}

pub fn row_item(
    ui: &Ui,
    leading: Option<El>,
    title: impl Into<String>,
    subtitle: Option<String>,
    trailing: Option<El>,
    handler: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let title = title.into();
    let mut r = row()
        .w_full()
        .min_h(if ui.compact { 56.0 } else { 64.0 })
        .px(S4)
        .py(S3)
        .gap(S3)
        .center_y()
        .fill(Color::TRANSPARENT)
        .hover_fill(ui.p.surface2)
        .press_fill(ui.p.surface3)
        .focusable(true)
        .role("button")
        .label(title.clone())
        .key(format!("row-{}", slug(&title)))
        .on_press(handler);
    if let Some(l) = leading {
        r = r.child(l);
    }
    let mut body = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(2.0)
        .child(
            text(title)
                .font(ui.ty.card_title())
                .color(ui.p.text)
                .wrap()
                .max_lines(2),
        );
    if let Some(sub) = subtitle {
        if !sub.trim().is_empty() {
            body = body.child(
                text(sub)
                    .font(ui.ty.caption())
                    .color(ui.text2())
                    .wrap()
                    .max_lines(2),
            );
        }
    }
    r = r.child(body);
    if let Some(t) = trailing {
        r = r.child(t);
    } else {
        r = r.child(icon(&icons::CHEVRON_RIGHT, 16.0).color(ui.text3()));
    }
    r
}

pub fn input_row(ui: &Ui, ic: Option<&'static Icon>, field: El) -> El {
    let mut r = row()
        .w_full()
        .min_h(CONTROL)
        .px(S3)
        .py(if ui.compact { 8.0 } else { 9.0 })
        .gap(S2)
        .center_y()
        .fill(ui.p.surface2)
        .radius(R_MD)
        .border(BORDER, ui.border());
    if let Some(ic) = ic {
        r = r.child(icon(ic, 16.0).color(ui.text3()));
    }
    r.child(field.grow(1.0).min_w(0.0))
}

pub fn text_field(
    ui: &Ui,
    edit: &rune::TextEdit,
    placeholder: &str,
    ic: Option<&'static Icon>,
    lens: impl for<'a> Fn(&'a mut State) -> &'a mut rune::TextEdit + 'static,
) -> El {
    let field = rune::text_input(edit, ui.ty.body())
        .single_line()
        .font(ui.ty.body())
        .color(ui.p.text)
        .placeholder(placeholder, ui.text3())
        .caret(ui.p.accent, ui.p.accent.alpha(0.25))
        .key(format!("field-{}", slug(placeholder)))
        .label(placeholder)
        .on_edit(lens);
    input_row(ui, ic, field)
}

pub fn username_field(
    ui: &Ui,
    edit: &rune::TextEdit,
    placeholder: &str,
    lens: impl for<'a> Fn(&'a mut State) -> &'a mut rune::TextEdit + 'static,
) -> El {
    username_field_with(ui, edit, placeholder, true, lens)
}

pub fn username_field_with(
    ui: &Ui,
    edit: &rune::TextEdit,
    placeholder: &str,
    autofocus: bool,
    lens: impl for<'a> Fn(&'a mut State) -> &'a mut rune::TextEdit + 'static,
) -> El {
    let mut field = rune::text_input(edit, ui.ty.body())
        .single_line()
        .font(ui.ty.body())
        .color(ui.p.text)
        .placeholder(placeholder, ui.text3())
        .caret(ui.p.accent, ui.p.accent.alpha(0.25))
        .autocapitalize(Autocapitalize::None)
        .autocorrect(false)
        .spellcheck(false)
        .autofill(Autofill::Username)
        .enter_key_hint(EnterKeyHint::Next)
        .key(format!("field-{}", slug(placeholder)))
        .label(placeholder)
        .on_edit(lens);
    if autofocus {
        field = field.autofocus();
    }
    input_row(ui, None, field)
}

pub fn token_field(
    ui: &Ui,
    secret: &rune::SecretInput,
    placeholder: &str,
    lens: impl for<'a> Fn(&'a mut State) -> &'a mut rune::SecretInput + 'static,
) -> El {
    let revealed = secret.is_revealed();
    let field = rune::secret_input(secret, ui.ty.body())
        .font(ui.ty.body())
        .color(ui.p.text)
        .placeholder(placeholder, ui.text3())
        .caret(ui.p.accent, ui.p.accent.alpha(0.25))
        .revealed(revealed)
        .enter_key_hint(EnterKeyHint::Done)
        .key(format!("field-{}", slug(placeholder)))
        .label(placeholder)
        .on_secret_edit(lens)
        .on_submit(|s: &mut State, tx: &mut Tx| {
            s.submit_connect();
            tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
            tx.instant();
        });
    let toggle = el()
        .size(32.0, 32.0)
        .radius(R_SM)
        .center()
        .fill(Color::TRANSPARENT)
        .hover_fill(ui.p.surface3)
        .press_fill(ui.p.surface3)
        .press_scale(0.95)
        .hit_slop(ui.slop(4.0))
        .focusable(true)
        .role("button")
        .label(if revealed { "Hide API token" } else { "Show API token" })
        .key("token-reveal")
        .on_press(|s: &mut State, tx: &mut Tx| {
            s.token_input.toggle_visibility();
            tx.instant();
            tx.haptic(Haptic::Selection);
        })
        .child(
            icon(if revealed { &icons::EYE_OFF } else { &icons::EYE }, 18.0).color(ui.text2()),
        );
    input_row(ui, None, field).child(toggle)
}

pub fn empty_state(
    ui: &Ui,
    title: &str,
    body: &str,
    action: Option<El>,
) -> El {
    col()
        .w_full()
        .items_center()
        .py(S6)
        .px(S5)
        .gap(S2)
        .child(
            text(title)
                .font(ui.ty.section())
                .color(ui.p.text)
                .w_full()
                .align(Align::Center)
                .wrap(),
        )
        .child(
            text(body)
                .font(ui.ty.body_small())
                .color(ui.text2())
                .w_full()
                .align(Align::Center)
                .wrap(),
        )
        .children(action)
}

pub fn error_state(
    ui: &Ui,
    title: &str,
    message: &str,
    guidance: &str,
    retry: Option<El>,
) -> El {
    col()
        .w_full()
        .items_center()
        .py(S6)
        .px(S4)
        .gap(S2)
        .child(
            text(title)
                .font(ui.ty.section())
                .color(ui.p.text)
                .w_full()
                .align(Align::Center)
                .wrap(),
        )
        .child(
            text(message)
                .font(ui.ty.body_small())
                .color(ui.text2())
                .w_full()
                .align(Align::Center)
                .wrap(),
        )
        .child(
            text(guidance)
                .font(ui.ty.caption())
                .color(ui.text3())
                .w_full()
                .align(Align::Center)
                .wrap(),
        )
        .children(retry)
}

pub fn spinner(ui: &Ui, size: f32, color: Color) -> El {
    let _ = ui;
    icon(&icons::LOADER_CIRCLE, size)
        .color(color)
        .looping(LoopSpec::rotation(0.85).essential(true))
}

pub fn loading_state(ui: &Ui, label: &str) -> El {
    row()
        .w_full()
        .center()
        .py(S6)
        .gap(S2)
        .child(spinner(ui, 20.0, ui.accent_text()))
        .child(text(label).font(ui.ty.caption()).color(ui.text2()))
}

pub fn banner(ui: &Ui, message: &str, color: Color, action: Option<El>) -> El {
    banner_with(ui, el().w(2.0).h(16.0).radius(R_SM).fill(color), message, action)
}

pub fn banner_with(ui: &Ui, leading: El, message: &str, action: Option<El>) -> El {
    row()
        .w_full()
        .px(S4)
        .py(S2)
        .gap(S2)
        .center_y()
        .fill(ui.p.surface2)
        .border_sides([0.0, 0.0, BORDER, 0.0], ui.border())
        .shadow(2.0, 8.0, ui.p.shadow)
        .child(leading)
        .child(
            text(message)
                .font(ui.ty.caption())
                .color(ui.text2())
                .grow(1.0)
                .min_w(0.0)
                .wrap(),
        )
        .children(action)
}

pub fn scroll_body(ui: &Ui, s: &State, content: El, insets: Insets, bottom_pad: f32) -> El {
    let mut scroller = col()
        .key("scroll-body")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .always_bounce_y(true);
    if s.connected {
        scroller = scroller
            .on_scroll_offset_state(|s: &mut State, pos: ScrollPos, tx: &mut Tx| {
                if s.syncing {
                    s.pull_armed = false;
                    if s.set_pull(64.0, true) {
                        tx.live_only();
                    }
                    return;
                }
                let pull = if pos.offset[1] <= 0.0 {
                    (-pos.offset[1]).clamp(0.0, 96.0)
                } else {
                    0.0
                };
                match pos.phase {
                    ScrollPhase::Tracking => {
                        let armed = pull >= PULL_TRIGGER;
                        let was_armed = s.pull_armed;
                        if armed && !was_armed {
                            tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                        }
                        s.pull_armed = armed;
                        if s.set_pull(pull, false) {
                            tx.live_only();
                        }
                    }
                    ScrollPhase::Returning => {
                        if s.pull_armed && s.connected {
                            s.pull_armed = false;
                            s.set_pull(64.0, true);
                            s.refresh_current();
                            tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                            tx.instant();
                        } else if s.pull_opacity.get() > 0.0 {
                            if s.set_pull(pull, false) {
                                tx.live_only();
                            }
                        } else if s.set_pull(0.0, false) {
                            tx.live_only();
                        }
                    }
                    _ => {
                        if s.pull_armed && s.connected {
                            s.pull_armed = false;
                            s.set_pull(64.0, true);
                            s.refresh_current();
                            tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                            tx.instant();
                        } else if s.pull_armed || s.set_pull(0.0, false) {
                            s.pull_armed = false;
                            tx.live_only();
                        }
                    }
                }
            })
            .on_scroll_end_state(|s: &mut State, _pos: ScrollPos, tx: &mut Tx| {
                if s.syncing {
                    return;
                }
                if s.pull_armed && s.connected {
                    s.pull_armed = false;
                    s.set_pull(64.0, true);
                    s.refresh_current();
                    tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                    tx.instant();
                } else {
                    s.pull_armed = false;
                    if s.set_pull(0.0, false) {
                        tx.live_only();
                    }
                }
            });
    }
    let inner = col()
        .w_full()
        .gap(S4)
        .pl(insets.left + PAGE_PAD)
        .pr(insets.right + PAGE_PAD)
        .pt(S2 + if s.syncing { 44.0 } else { 0.0 })
        .pb(bottom_pad.max(insets.keyboard + S6))
        .child(content);
    let mut wrap = col()
        .key("scroll-wrap")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(scroller.child(inner));
    if s.connected {
        let opacity = s.pull_opacity.clone();
        let offset = s.pull_offset.clone();
        let label = if s.syncing { "Refreshing…" } else { "Pull to refresh" };
        let indicator = row()
            .key("pull-indicator")
            .absolute(0.0, 0.0)
            .w_full()
            .h(44.0)
            .center()
            .inert()
            .a11y_hidden()
            .live_opacity(&opacity)
            .live_offset(&offset)
            .child(
                row()
                    .h(32.0)
                    .px(S3)
                    .gap(S2)
                    .center_y()
                    .radius(R_MD)
                    .fill(ui.p.surface2)
                    .border(BORDER, ui.border())
                    .shadow(2.0, 8.0, ui.p.shadow)
                    .child(spinner(ui, 16.0, ui.accent_text()))
                    .child(text(label).font(ui.ty.caption()).color(ui.text2())),
            );
        wrap = wrap.child(indicator);
    }
    wrap
}

pub fn toggle(ui: &Ui, on: bool) -> El {
    let track = row()
        .w(44.0)
        .h(26.0)
        .radius(R_MD)
        .padding(3.0)
        .fill(if on { ui.p.accent } else { ui.p.surface3 })
        .motion(MOTION);
    let track = if on { track.justify_end() } else { track.justify_start() };
    track.child(
        el()
            .size(20.0, 20.0)
            .radius(R_SM)
            .fill(if on { ui.p.on_accent } else { ui.p.text2 }),
    )
}

pub fn setting_row(
    ui: &Ui,
    title: &str,
    subtitle: Option<&str>,
    trailing: El,
    handler: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let mut body = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(2.0)
        .child(text(title).font(ui.ty.card_title()).color(ui.p.text).wrap().max_lines(2));
    if let Some(sub) = subtitle {
        body = body.child(text(sub).font(ui.ty.caption()).color(ui.text2()).wrap().max_lines(3));
    }
    let mut r = row()
        .w_full()
        .min_h(if ui.compact { 56.0 } else { 64.0 })
        .px(S4)
        .py(S3)
        .gap(S3)
        .center_y()
        .fill(Color::TRANSPARENT)
        .hover_fill(ui.p.surface2)
        .press_fill(ui.p.surface3)
        .focusable(true)
        .role("button")
        .label(title)
        .key(format!("setting-{}", slug(title)))
        .on_press(handler)
        .child(body)
        .child(trailing);
    if let Some(sub) = subtitle {
        r = r.role_description(sub);
    }
    r
}

pub fn setting_row_switch(
    ui: &Ui,
    title: &str,
    subtitle: Option<&str>,
    on: bool,
    handler: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let mut body = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(2.0)
        .child(text(title).font(ui.ty.card_title()).color(ui.p.text).wrap().max_lines(2));
    if let Some(sub) = subtitle {
        body = body.child(text(sub).font(ui.ty.caption()).color(ui.text2()).wrap().max_lines(3));
    }
    let mut r = row()
        .w_full()
        .min_h(if ui.compact { 56.0 } else { 64.0 })
        .px(S4)
        .py(S3)
        .gap(S3)
        .center_y()
        .fill(Color::TRANSPARENT)
        .hover_fill(ui.p.surface2)
        .press_fill(ui.p.surface3)
        .focusable(true)
        .role("switch")
        .checked(on)
        .label(title)
        .key(format!("setting-{}", slug(title)))
        .on_press(handler)
        .child(body)
        .child(toggle(ui, on));
    if let Some(sub) = subtitle {
        r = r.role_description(sub);
    }
    r
}

pub fn chip_tab(
    ui: &Ui,
    label: &str,
    active: bool,
    handler: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    chip_tab_key(ui, slug(label), label, active, handler)
}

pub fn chip_tab_key(
    ui: &Ui,
    key: impl Into<String>,
    label: &str,
    active: bool,
    handler: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let key = key.into();
    row()
        .h(36.0)
        .px(S3)
        .radius(R_MD)
        .center()
        .fill(if active { ui.p.accent } else { ui.p.surface2 })
        .border(BORDER, if active { ui.p.accent } else { ui.border() })
        .hover_fill(if active { ui.p.accent_pressed } else { ui.p.surface3 })
        .press_fill(if active { ui.p.accent_pressed } else { ui.p.surface3 })
        .press_scale(0.97)
        .hit_slop(ui.slop(4.0))
        .focusable(true)
        .role("tab")
        .a11y_selected(active)
        .label(label)
        .key(format!("chip-{key}"))
        .on_press(handler)
        .child(
            text(label)
                .font(ui.ty.button())
                .color(if active { ui.p.on_accent } else { ui.text2() })
                .truncate(),
        )
}

pub fn action_row(
    ui: &Ui,
    label: &str,
    color: Color,
    trailing: Option<El>,
    handler: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let mut r = row()
        .w_full()
        .min_h(52.0)
        .px(S4)
        .py(S3)
        .gap(S3)
        .center_y()
        .fill(Color::TRANSPARENT)
        .hover_fill(ui.p.surface2)
        .press_fill(ui.p.surface3)
        .focusable(true)
        .role("button")
        .label(label)
        .key(format!("action-{}", slug(label)))
        .on_press(handler)
        .child(
            text(label)
                .font(ui.ty.body_medium())
                .color(color)
                .grow(1.0)
                .min_w(0.0)
                .truncate(),
        );
    if let Some(t) = trailing {
        r = r.child(t);
    }
    r
}

pub fn toast_view(ui: &Ui, toast: &Toast) -> El {
    let color = match toast.kind {
        ToastKind::Info => ui.p.text,
        ToastKind::Success => ui.p.success,
        ToastKind::Error => ui.danger_text(),
    };
    row()
        .max_w(360.0)
        .min_h(44.0)
        .px(S4)
        .py(S2)
        .gap(S2)
        .center_y()
        .fill(ui.p.surface3)
        .radius(R_MD)
        .border(BORDER, ui.p.border_strong)
        .shadow(SHADOW_Y, SHADOW_BLUR, ui.p.shadow)
        .role("status")
        .child(el().w(2.0).h(16.0).radius(R_SM).fill(color))
        .child(
            text(toast.message.clone())
                .font(ui.ty.caption_medium())
                .color(ui.p.text)
                .wrap()
                .max_lines(2),
        )
}

fn tab_item(
    ui: &Ui,
    ic: &'static Icon,
    label: &str,
    active: bool,
    badge: usize,
    handler: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let mut icon_box = el()
        .w(48.0)
        .h(28.0)
        .radius(R_MD)
        .fill(if active { ui.p.surface3 } else { Color::TRANSPARENT })
        .center()
        .child(icon(ic, 20.0).color(if active { ui.p.text } else { ui.text3() }));
    if badge > 0 {
        let label = if badge > 99 { "99+".to_string() } else { badge.to_string() };
        icon_box = icon_box.child(
            el()
                .absolute(31.0, -2.0)
                .min_w(16.0)
                .h(16.0)
                .px(4.0)
                .radius(R_MD)
                .fill(ui.p.danger)
                .center()
                .child(text(label).font(ui.ty.mono_small()).color(ui.p.on_accent)),
        );
    }
    col()
        .grow(1.0)
        .h_full()
        .center()
        .gap(2.0)
        .focusable(true)
        .role("tab")
        .a11y_selected(active)
        .label(label)
        .key(format!("tab-{}", slug(label)))
        .on_press(handler)
        .child(icon_box)
        .child(
            text(label)
                .font(ui.ty.caption_medium())
                .color(if active { ui.p.text } else { ui.text3() }),
        )
}

pub fn tab_bar(ui: &Ui, s: &State, insets: Insets) -> El {
    let needs_action = s.needs_action_count();
    row()
        .key("tab-bar")
        .w_full()
        .h(TAB_BAR + insets.bottom)
        .pb(insets.bottom)
        .pl(insets.left)
        .pr(insets.right)
        .fill(ui.p.nav)
        .border_sides([BORDER, 0.0, 0.0, 0.0], ui.p.nav_border)
        .items_center()
        .child(tab_item(ui, &icons::HOUSE, "Home", s.tab == Tab::Home, 0, |s, tx| {
            s.tap_tab(Tab::Home, tx);
            tx.haptic(Haptic::Selection);
        }))
        .child(tab_item(ui, &icons::INBOX, "Inbox", s.tab == Tab::Inbox, needs_action, |s, tx| {
            s.tap_tab(Tab::Inbox, tx);
            tx.haptic(Haptic::Selection);
        }))
        .child(tab_item(ui, &icons::LAYOUT_GRID, "Programs", s.tab == Tab::Programs, 0, |s, tx| {
            s.tap_tab(Tab::Programs, tx);
            tx.haptic(Haptic::Selection);
        }))
        .child(tab_item(ui, &icons::ACTIVITY, "Hacktivity", s.tab == Tab::Hacktivity, 0, |s, tx| {
            s.tap_tab(Tab::Hacktivity, tx);
            tx.haptic(Haptic::Selection);
        }))
        .child(tab_item(ui, &icons::USER_ROUND, "Account", s.tab == Tab::Account, 0, |s, tx| {
            s.tap_tab(Tab::Account, tx);
            tx.haptic(Haptic::Selection);
        }))
}

pub fn notifications_button(ui: &Ui, unread: usize) -> El {
    let mut b = icon_button(ui, &icons::BELL, "Notifications", |s, tx| {
        s.open_notifications();
        tx.haptic(Haptic::Selection);
    });
    if unread > 0 {
        let label = if unread > 99 { "99+".to_string() } else { unread.to_string() };
        b = b.child(
            el()
                .absolute(26.0, 6.0)
                .min_w(16.0)
                .h(16.0)
                .px(4.0)
                .radius(R_MD)
                .fill(ui.p.danger)
                .center()
                .child(text(label).font(ui.ty.mono_small()).color(ui.p.on_accent)),
        );
    }
    b
}

pub fn search_button(ui: &Ui) -> El {
    icon_button(ui, &icons::SEARCH, "Search", |s, tx| {
        s.open_search();
        tx.haptic(Haptic::Selection);
    })
}

pub fn settings_button(ui: &Ui) -> El {
    icon_button(ui, &icons::SETTINGS, "Settings", |s, tx| {
        s.open_settings();
        tx.haptic(Haptic::Selection);
    })
}

pub fn stat_tile(ui: &Ui, label: &str, value: &str, color: Color) -> El {
    col()
        .grow(1.0)
        .min_w(0.0)
        .fill(ui.p.surface)
        .radius(R_LG)
        .border(BORDER, ui.border())
        .shadow(2.0, 8.0, ui.p.shadow)
        .padding(S3)
        .gap(S1)
        .child(text(value).font(ui.ty.stat()).color(color).truncate())
        .child(text(label).font(ui.ty.caption()).color(ui.text2()).truncate())
}

pub fn info_row(ui: &Ui, label: &str, value: &str) -> El {
    row()
        .w_full()
        .justify_between()
        .items_start()
        .gap(S3)
        .child(text(label).font(ui.ty.caption()).color(ui.text2()))
        .child(
            text(value)
                .font(ui.ty.caption_medium())
                .color(ui.p.text)
                .max_w(220.0)
                .align(Align::End)
                .wrap(),
        )
}

pub use crate::markdown::markdown_blocks;

pub fn detail_markdown(ui: &Ui, label: &str, value: &str) -> El {
    let has_heading = value
        .lines()
        .find(|l| !l.trim().is_empty())
        .map(|l| l.trim_start().starts_with('#'))
        .unwrap_or(false);
    let mut c = col().w_full().gap(3.0);
    if !has_heading {
        c = c.child(section_label(ui, label));
    }
    c.child(markdown_blocks(ui, value))
}

pub fn detail_block(ui: &Ui, label: &str, value: &str) -> El {
    col()
        .w_full()
        .gap(3.0)
        .child(section_label(ui, label))
        .child(
            text(value)
                .font(ui.ty.body_small())
                .color(ui.p.text)
                .w_full()
                .wrap()
                .selectable(true),
        )
}
