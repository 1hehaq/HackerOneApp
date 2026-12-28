//! Markdown rendering with GFM blocks, inline styling, tables, task lists, and syntax highlighting.

use rune::tok::TextStyle;
use rune::{Align, Color, El, Span, Tx, col, el, icon, row, text};
use rune_highlights::{Highlighter, Lang, Token};
use rune_markdown::{
    Alignment as MdAlign, BlockQuoteKind, CodeBlockKind, Event, Options, Parser, Tag, TagEnd,
};

use crate::icons;
use crate::state::State;
use crate::theme::*;

#[derive(Clone, Debug)]
enum Block {
    Paragraph(Vec<Inline>),
    Heading(u8, Vec<Inline>),
    Code { lang: String, text: String },
    Quote(Option<BlockQuoteKind>, Vec<Block>),
    List { ordered: bool, start: u64, items: Vec<Vec<Block>> },
    Table { alignments: Vec<MdAlign>, head: Vec<Vec<Inline>>, rows: Vec<Vec<Vec<Inline>>> },
    Rule,
    Html(String),
    Footnote(String, Vec<Block>),
}

#[derive(Clone, Debug)]
enum Inline {
    Text(String),
    Code(String),
    Math(String),
    Strong(Vec<Inline>),
    Emphasis(Vec<Inline>),
    Strike(Vec<Inline>),
    Link { url: String, children: Vec<Inline> },
    Image { url: String, alt: Vec<Inline> },
    SoftBreak,
    HardBreak,
    Task(bool),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct RunStyle {
    bold: bool,
    italic: bool,
    strike: bool,
    code: bool,
    link: bool,
    math: bool,
}

#[derive(Clone, Debug)]
struct Run {
    text: String,
    style: RunStyle,
}

pub fn markdown_blocks(ui: &Ui, input: &str) -> El {
    let blocks = parse_markdown(input);
    let mut children = Vec::new();
    for (i, block) in blocks.iter().enumerate() {
        let child = render_block(ui, block, i);
        children.push(el().key(format!("md-{i}")).w_full().child(child));
    }
    if children.is_empty() {
        children.push(
            el()
                .key("md-empty")
                .w_full()
                .child(
                    text("No content provided.")
                        .font(ui.ty.body_small())
                        .color(ui.text2()),
                ),
        );
    }
    col().w_full().gap(S3).children(children)
}

fn parse_markdown(input: &str) -> Vec<Block> {
    let mut events = Parser::new_ext(input, Options::all()).peekable();
    parse_blocks_until(&mut events, &|_| false)
}

fn parse_blocks_until<'a>(
    events: &mut std::iter::Peekable<Parser<'a>>,
    stop: &dyn Fn(&Event<'a>) -> bool,
) -> Vec<Block> {
    let mut blocks = Vec::new();
    while let Some(ev) = events.peek() {
        if stop(ev) {
            events.next();
            break;
        }
        let ev = events.next().unwrap();
        if is_inline_event(&ev) {
            let mut inlines = Vec::new();
            push_inline_event(events, ev, &mut inlines);
            while let Some(next) = events.peek() {
                if stop(next) || !is_inline_event(next) {
                    break;
                }
                let next = events.next().unwrap();
                push_inline_event(events, next, &mut inlines);
            }
            if !inlines.is_empty() {
                blocks.push(Block::Paragraph(inlines));
            }
            continue;
        }
        match ev {
            Event::Start(Tag::Paragraph) => {
                let inlines = collect_inlines(events, TagEnd::Paragraph);
                if !inlines.is_empty() {
                    blocks.push(Block::Paragraph(inlines));
                }
            }
            Event::Start(Tag::Heading { level, .. }) => {
                let inlines = collect_inlines(events, TagEnd::Heading(level));
                blocks.push(Block::Heading(level as u8, inlines));
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                let lang = match kind {
                    CodeBlockKind::Fenced(info) => {
                        info.split_whitespace().next().unwrap_or("").to_string()
                    }
                    CodeBlockKind::Indented => String::new(),
                };
                let mut code = String::new();
                while let Some(ev) = events.next() {
                    match ev {
                        Event::Text(t) => code.push_str(&t),
                        Event::End(TagEnd::CodeBlock) => break,
                        _ => {}
                    }
                }
                blocks.push(Block::Code { lang, text: code });
            }
            Event::Start(Tag::BlockQuote(kind)) => {
                let inner = parse_blocks_until(events, &|e| {
                    matches!(e, Event::End(TagEnd::BlockQuote(_)))
                });
                blocks.push(Block::Quote(kind, inner));
            }
            Event::Start(Tag::List(start)) => {
                let ordered = start.is_some();
                let start = start.unwrap_or(1);
                let mut items = Vec::new();
                while let Some(ev) = events.next() {
                    match ev {
                        Event::Start(Tag::Item) => {
                            let item = parse_blocks_until(events, &|e| {
                                matches!(e, Event::End(TagEnd::Item))
                            });
                            items.push(item);
                        }
                        Event::End(TagEnd::List(_)) => break,
                        _ => {}
                    }
                }
                blocks.push(Block::List { ordered, start, items });
            }
            Event::Start(Tag::Table(alignments)) => {
                let mut head = Vec::new();
                let mut rows = Vec::new();
                while let Some(ev) = events.next() {
                    match ev {
                        Event::Start(Tag::TableHead) => {
                            let mut cells = Vec::new();
                            while let Some(ev) = events.next() {
                                match ev {
                                    Event::Start(Tag::TableCell) => {
                                        cells.push(collect_inlines(events, TagEnd::TableCell));
                                    }
                                    Event::Start(Tag::TableRow) => {
                                        cells = parse_table_row(events);
                                    }
                                    Event::End(TagEnd::TableHead) => break,
                                    _ => {}
                                }
                            }
                            head = cells;
                        }
                        Event::Start(Tag::TableRow) => rows.push(parse_table_row(events)),
                        Event::End(TagEnd::Table) => break,
                        _ => {}
                    }
                }
                blocks.push(Block::Table { alignments, head, rows });
            }
            Event::Start(Tag::FootnoteDefinition(label)) => {
                let inner = parse_blocks_until(events, &|e| {
                    matches!(e, Event::End(TagEnd::FootnoteDefinition))
                });
                blocks.push(Block::Footnote(label.to_string(), inner));
            }
            Event::Start(Tag::HtmlBlock) => {
                let mut html = String::new();
                while let Some(ev) = events.next() {
                    match ev {
                        Event::Html(t) | Event::Text(t) => html.push_str(&t),
                        Event::End(TagEnd::HtmlBlock) => break,
                        _ => {}
                    }
                }
                blocks.push(Block::Html(html));
            }
            Event::Rule => blocks.push(Block::Rule),
            Event::End(_) => break,
            _ => {}
        }
    }
    blocks
}

fn parse_table_row<'a>(events: &mut std::iter::Peekable<Parser<'a>>) -> Vec<Vec<Inline>> {
    let mut cells = Vec::new();
    while let Some(ev) = events.next() {
        match ev {
            Event::Start(Tag::TableCell) => {
                cells.push(collect_inlines(events, TagEnd::TableCell));
            }
            Event::End(TagEnd::TableRow) => break,
            _ => {}
        }
    }
    cells
}

fn is_inline_event(ev: &Event<'_>) -> bool {
    matches!(
        ev,
        Event::Text(_)
            | Event::Code(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::Html(_)
            | Event::InlineHtml(_)
            | Event::FootnoteReference(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::TaskListMarker(_)
            | Event::Start(
                Tag::Strong
                    | Tag::Emphasis
                    | Tag::Strikethrough
                    | Tag::Link { .. }
                    | Tag::Image { .. }
            )
    )
}

fn push_inline_event<'a>(
    events: &mut std::iter::Peekable<Parser<'a>>,
    ev: Event<'a>,
    out: &mut Vec<Inline>,
) -> bool {
    match ev {
        Event::Text(t) => out.push(Inline::Text(t.to_string())),
        Event::Code(t) => out.push(Inline::Code(t.to_string())),
        Event::InlineMath(t) | Event::DisplayMath(t) => out.push(Inline::Math(t.to_string())),
        Event::SoftBreak => out.push(Inline::SoftBreak),
        Event::HardBreak => out.push(Inline::HardBreak),
        Event::TaskListMarker(checked) => out.push(Inline::Task(checked)),
        Event::Html(t) | Event::InlineHtml(t) => out.push(Inline::Code(t.to_string())),
        Event::FootnoteReference(label) => out.push(Inline::Text(format!("[^{label}]"))),
        Event::Start(Tag::Strong) => {
            out.push(Inline::Strong(collect_inlines(events, TagEnd::Strong)));
        }
        Event::Start(Tag::Emphasis) => {
            out.push(Inline::Emphasis(collect_inlines(events, TagEnd::Emphasis)));
        }
        Event::Start(Tag::Strikethrough) => {
            out.push(Inline::Strike(collect_inlines(events, TagEnd::Strikethrough)));
        }
        Event::Start(Tag::Link { dest_url, .. }) => {
            let children = collect_inlines(events, TagEnd::Link);
            out.push(Inline::Link { url: dest_url.to_string(), children });
        }
        Event::Start(Tag::Image { dest_url, .. }) => {
            let alt = collect_inlines(events, TagEnd::Image);
            out.push(Inline::Image { url: dest_url.to_string(), alt });
        }
        Event::Start(Tag::Paragraph) => {
            let inner = collect_inlines(events, TagEnd::Paragraph);
            out.extend(inner);
        }
        _ => return false,
    }
    true
}

fn collect_inlines<'a>(
    events: &mut std::iter::Peekable<Parser<'a>>,
    end: TagEnd,
) -> Vec<Inline> {
    let mut out = Vec::new();
    while let Some(ev) = events.next() {
        match ev {
            Event::End(e) if e == end => break,
            other => {
                push_inline_event(events, other, &mut out);
            }
        }
    }
    out
}

fn plain_text(inlines: &[Inline]) -> String {
    let mut out = String::new();
    for inline in inlines {
        match inline {
            Inline::Text(t) | Inline::Code(t) | Inline::Math(t) => out.push_str(t),
            Inline::Strong(c) | Inline::Emphasis(c) | Inline::Strike(c) => out.push_str(&plain_text(c)),
            Inline::Link { children, .. } => out.push_str(&plain_text(children)),
            Inline::Image { alt, .. } => out.push_str(&plain_text(alt)),
            Inline::SoftBreak => out.push(' '),
            Inline::HardBreak => out.push('\n'),
            Inline::Task(checked) => out.push_str(if *checked { "[x] " } else { "[ ] " }),
        }
    }
    out
}

fn flatten_inlines(inlines: &[Inline], style: RunStyle, out: &mut Vec<Run>) {
    for inline in inlines {
        match inline {
            Inline::Text(t) => push_run(out, t, style),
            Inline::Code(t) => {
                let mut s = style;
                s.code = true;
                push_run(out, t, s);
            }
            Inline::Math(t) => {
                let mut s = style;
                s.math = true;
                push_run(out, t, s);
            }
            Inline::Strong(children) => {
                let mut s = style;
                s.bold = true;
                flatten_inlines(children, s, out);
            }
            Inline::Emphasis(children) => {
                let mut s = style;
                s.italic = true;
                flatten_inlines(children, s, out);
            }
            Inline::Strike(children) => {
                let mut s = style;
                s.strike = true;
                flatten_inlines(children, s, out);
            }
            Inline::Link { url, children } => {
                let mut s = style;
                s.link = true;
                let before = out.len();
                flatten_inlines(children, s, out);
                if out.len() == before && !url.is_empty() {
                    push_run(out, url, s);
                }
            }
            Inline::Image { url, alt } => {
                let mut s = style;
                s.link = true;
                let alt_text = plain_text(alt);
                let label = if alt_text.trim().is_empty() {
                    format!("[image]({url})")
                } else {
                    format!("[image: {alt_text}]({url})")
                };
                push_run(out, &label, s);
            }
            Inline::SoftBreak => push_run(out, " ", style),
            Inline::HardBreak => push_run(out, "\n", style),
            Inline::Task(checked) => {
                push_run(out, if *checked { "[x] " } else { "[ ] " }, style);
            }
        }
    }
}

fn push_run(out: &mut Vec<Run>, text: &str, style: RunStyle) {
    if text.is_empty() {
        return;
    }
    if let Some(last) = out.last_mut() {
        if last.style == style {
            last.text.push_str(text);
            return;
        }
    }
    out.push(Run { text: text.to_string(), style });
}

fn render_inline_text(
    ui: &Ui,
    inlines: &[Inline],
    style: TextStyle,
    base_color: Color,
    align: Option<Align>,
) -> El {
    let mut runs = Vec::new();
    flatten_inlines(inlines, RunStyle::default(), &mut runs);
    render_runs(ui, &runs, style, base_color, align)
}

fn render_runs(
    ui: &Ui,
    runs: &[Run],
    style: TextStyle,
    base_color: Color,
    align: Option<Align>,
) -> El {
    let mut full = String::new();
    let mut spans = Vec::new();
    for run in runs {
        if run.text.is_empty() {
            continue;
        }
        let start = full.len();
        full.push_str(&run.text);
        let end = full.len();
        let s = run.style;
        if s.code || s.bold || s.italic || s.strike || s.link || s.math {
            let mut span = Span::new(start, end);
            let mut color = base_color;
            if s.code {
                span = span.mono().bg(ui.p.surface2, 3.0);
                color = ui.p.text;
            }
            if s.bold {
                span = span.bold();
            }
            if s.italic {
                span = span.italic();
            }
            if s.strike {
                color = ui.text3();
                span = span.underline(ui.text3());
            }
            if s.link {
                color = ui.accent_text();
                span = span.underline(ui.accent_text());
            }
            if s.math {
                span = span.mono();
                color = ui.p.warning;
            }
            spans.push(span.color(color));
        }
    }
    let mut t = text(full)
        .font(style)
        .color(base_color)
        .w_full()
        .wrap()
        .wrap_anywhere()
        .selectable(true);
    if let Some(a) = align {
        t = t.align(a);
    }
    if !spans.is_empty() {
        t = t.spans(spans);
    }
    t
}

fn render_block(ui: &Ui, block: &Block, index: usize) -> El {
    match block {
        Block::Paragraph(inlines) => {
            if inlines.is_empty() {
                el()
            } else {
                render_inline_text(ui, inlines, ui.ty.body_small(), ui.p.text, None)
            }
        }
        Block::Heading(level, inlines) => {
            let style = match level {
                1 => ui.ty.title(),
                2 => ui.ty.section(),
                3 => ui.ty.card_title(),
                _ => ui.ty.body_medium(),
            };
            let mut h = render_inline_text(ui, inlines, style, ui.p.text, None);
            if *level <= 2 {
                h = h.pt(S2);
            } else if *level == 3 {
                h = h.pt(S1);
            }
            h
        }
        Block::Code { lang, text } => render_code_block(ui, lang, text),
        Block::Quote(kind, blocks) => render_quote(ui, *kind, blocks),
        Block::List { ordered, start, items } => render_list(ui, *ordered, *start, items),
        Block::Table { alignments, head, rows } => render_table(ui, alignments, head, rows),
        Block::Rule => el().w_full().h(1.0).fill(ui.border()),
        Block::Html(html) => {
            let cleaned = html.trim();
            if cleaned.is_empty() {
                el()
            } else {
                render_code_block(ui, "html", cleaned)
            }
        }
        Block::Footnote(label, blocks) => col()
            .w_full()
            .gap(S1)
            .child(
                text(format!("[^{label}]"))
                    .font(ui.ty.mono_small())
                    .color(ui.text3()),
            )
            .child(render_blocks(ui, blocks, index)),
    }
}

fn render_blocks(ui: &Ui, blocks: &[Block], parent: usize) -> El {
    let mut c = col().w_full().gap(S2);
    for (i, block) in blocks.iter().enumerate() {
        let child = render_block(ui, block, i);
        c = c.child(
            el()
                .key(format!("md-{parent}-{i}"))
                .w_full()
                .child(child),
        );
    }
    c
}

fn render_quote(ui: &Ui, kind: Option<BlockQuoteKind>, blocks: &[Block]) -> El {
    let accent = match kind {
        Some(BlockQuoteKind::Warning) | Some(BlockQuoteKind::Caution) => ui.p.warning,
        Some(BlockQuoteKind::Tip) => ui.p.mint,
        Some(BlockQuoteKind::Important) => ui.p.pink,
        _ => ui.p.accent,
    };
    let mut body = col().w_full().gap(S2);
    if let Some(k) = kind {
        let label = match k {
            BlockQuoteKind::Note => "NOTE",
            BlockQuoteKind::Tip => "TIP",
            BlockQuoteKind::Important => "IMPORTANT",
            BlockQuoteKind::Warning => "WARNING",
            BlockQuoteKind::Caution => "CAUTION",
        };
        body = body.child(text(label).font(ui.ty.label()).color(accent));
    }
    body = body.child(render_blocks(ui, blocks, 0));
    row()
        .w_full()
        .gap(S3)
        .items_start()
        .fill(ui.p.surface2)
        .radius(R_MD)
        .border(BORDER, ui.border())
        .padding(S3)
        .child(el().w(3.0).min_h(20.0).fill(accent).radius(R_PILL))
        .child(body.grow(1.0).min_w(0.0))
}

fn render_list(ui: &Ui, ordered: bool, start: u64, items: &[Vec<Block>]) -> El {
    let mut list = col().w_full().gap(S2);
    for (idx, item) in items.iter().enumerate() {
        let mut blocks = item.clone();
        let mut task: Option<bool> = None;
        if let Some(Block::Paragraph(inlines)) = blocks.first_mut() {
            if let Some(Inline::Task(checked)) = inlines.first() {
                task = Some(*checked);
                inlines.remove(0);
                if let Some(Inline::Text(t)) = inlines.first_mut() {
                    *t = t.trim_start().to_string();
                }
            }
        }
        let marker = if let Some(checked) = task {
            icon(
                if checked { &icons::CHECK } else { &icons::SQUARE },
                14.0,
            )
            .color(if checked { ui.p.success } else { ui.text3() })
        } else if ordered {
            text(format!("{}.", start + idx as u64))
                .font(ui.ty.mono_small())
                .color(ui.accent_text())
                .w(24.0)
                .align(Align::End)
        } else {
            el().size(5.0, 5.0).radius(R_PILL).fill(ui.p.accent).mt(7.0)
        };
        let content = render_blocks(ui, &blocks, idx);
        list = list.child(
            row()
                .w_full()
                .gap(S2)
                .items_start()
                .child(marker)
                .child(content.grow(1.0).min_w(0.0)),
        );
    }
    list
}

fn render_table(
    ui: &Ui,
    alignments: &[MdAlign],
    head: &[Vec<Inline>],
    rows: &[Vec<Vec<Inline>>],
) -> El {
    let cols = alignments
        .len()
        .max(head.len())
        .max(rows.iter().map(|r| r.len()).max().unwrap_or(0))
        .max(1);
    let mut table = col()
        .w_full()
        .gap(0.0)
        .fill(ui.p.surface2)
        .radius(R_MD)
        .border(BORDER, ui.border())
        .clip_rounded(R_MD);
    if !head.is_empty() {
        table = table.child(render_table_row(ui, alignments, head, cols, true));
    }
    for (i, row) in rows.iter().enumerate() {
        if !head.is_empty() || i > 0 {
            table = table.child(el().w_full().h(1.0).fill(ui.border()));
        }
        table = table.child(render_table_row(ui, alignments, row, cols, false));
    }
    table
}

fn render_table_row(
    ui: &Ui,
    alignments: &[MdAlign],
    cells: &[Vec<Inline>],
    cols: usize,
    header: bool,
) -> El {
    let mut r = row().w_full().items_start();
    for i in 0..cols {
        let align = match alignments.get(i).copied().unwrap_or(MdAlign::None) {
            MdAlign::Center => Some(Align::Center),
            MdAlign::Right => Some(Align::End),
            _ => None,
        };
        let cell_inlines = cells.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
        let style = if header { ui.ty.caption_medium() } else { ui.ty.body_small() };
        let cell = render_inline_text(ui, cell_inlines, style, ui.p.text, align);
        r = r.child(col().grow(1.0).min_w(0.0).padding(S2).child(cell));
    }
    if header {
        r = r.fill(ui.p.surface3);
    }
    r
}

fn render_code_block(ui: &Ui, lang: &str, code: &str) -> El {
    let label = if lang.trim().is_empty() {
        "TEXT".to_string()
    } else {
        lang.trim().to_ascii_uppercase()
    };
    let mut highlighter = Highlighter::new();
    let lang_id = Lang::from_name_or_auto(lang);
    let tokens = highlighter.highlight(lang_id, code);
    let mut spans = Vec::new();
    for (range, token) in tokens {
        if range.start >= range.end || range.end > code.len() {
            continue;
        }
        spans.push(token_span(ui, range.start, range.end, token));
    }
    let code_owned = code.to_string();
    let copy_key = format!("copy-code-{:x}", hash_str(code));
    let header = row()
        .w_full()
        .justify_between()
        .center_y()
        .px(S3)
        .py(S2)
        .child(text(label).font(ui.ty.mono_small()).color(ui.text3()))
        .child(
            row()
                .h(28.0)
                .px(S2)
                .radius(R_SM)
                .center()
                .gap(S1)
                .fill(Color::TRANSPARENT)
                .hover_fill(ui.p.surface3)
                .press_fill(ui.p.surface3)
                .press_scale(0.95)
                .focusable(true)
                .role("button")
                .label("Copy code")
                .key(copy_key)
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.copy_text(tx, &code_owned, "Code");
                })
                .child(icon(&icons::COPY, 13.0).color(ui.text2()))
                .child(text("Copy").font(ui.ty.caption()).color(ui.text2())),
        );
    let mut code_text = text(code.to_string())
        .font(ui.ty.mono())
        .color(ui.p.text)
        .w_full()
        .wrap()
        .wrap_anywhere()
        .selectable(true);
    if !spans.is_empty() {
        code_text = code_text.spans(spans);
    }
    col()
        .w_full()
        .gap(0.0)
        .fill(ui.p.surface2)
        .radius(R_MD)
        .border(BORDER, ui.border())
        .clip_rounded(R_MD)
        .child(header)
        .child(el().w_full().h(1.0).fill(ui.border()))
        .child(col().w_full().padding(S3).child(code_text))
}

fn token_span(ui: &Ui, start: usize, end: usize, token: Token) -> Span {
    let name = token.name().to_ascii_lowercase();
    let mut span = Span::new(start, end);
    let color = if name.starts_with("comment") {
        ui.text3()
    } else if name.starts_with("string") {
        ui.p.mint
    } else if name.starts_with("keyword") {
        ui.p.pink
    } else if name.starts_with("number")
        || name.starts_with("constant")
        || name.starts_with("boolean")
    {
        ui.p.warning
    } else if name.starts_with("function") {
        ui.p.info
    } else if name.starts_with("type")
        || name.starts_with("constructor")
        || name.starts_with("class")
        || name.starts_with("namespace")
    {
        span = span.bold();
        ui.accent_text()
    } else if name.starts_with("variable")
        || name.starts_with("property")
        || name.starts_with("field")
    {
        ui.p.text
    } else if name.starts_with("operator") || name.starts_with("punctuation") {
        ui.text2()
    } else if name.starts_with("tag") || name.starts_with("attribute") {
        ui.p.warning
    } else if name.starts_with("label")
        || name.starts_with("preproc")
        || name.starts_with("directive")
        || name.starts_with("macro")
        || name.starts_with("selector")
    {
        ui.p.pink
    } else if name.starts_with("title") {
        ui.p.info
    } else if name.starts_with("diff.plus") {
        ui.p.mint
    } else if name.starts_with("diff.minus") {
        ui.p.danger_text
    } else if name.starts_with("escape") {
        ui.p.warning
    } else if name.starts_with("invalid") {
        ui.p.danger_text
    } else if name.starts_with("emphasis.strong") {
        span = span.bold();
        ui.p.text
    } else {
        ui.p.text
    };
    span.color(color)
}

fn hash_str(s: &str) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}




