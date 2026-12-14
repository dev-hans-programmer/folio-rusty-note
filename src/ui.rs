use super::*;

impl Folio {
    fn icon(glyph: Glyph) -> Icon {
        Icon::new(glyph).size(px(17.))
    }
    fn tool(id: &'static str, glyph: Glyph, tip: &'static str) -> Button {
        Button::new(id)
            .ghost()
            .small()
            .icon(Self::icon(glyph))
            .accessibility_label(tip)
            .tooltip(tip)
    }
    fn nav(
        &self,
        id: impl Into<ElementId>,
        glyph: Glyph,
        label: impl Into<SharedString>,
        filter: Filter,
        count: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let active = self.filter == filter && self.search_ids.is_none();
        let label: SharedString = label.into();
        div()
            .id(id)
            .role(Role::Button)
            .aria_label(label.clone())
            .flex()
            .items_center()
            .gap_3()
            .h(px(39.))
            .px_3()
            .rounded(px(7.))
            .cursor_pointer()
            .text_size(px(13.))
            .text_color(rgb(if active { GREEN } else { 0x626c62 }))
            .when(active, |s| {
                s.bg(rgb(0xe0e9dd)).font_weight(FontWeight::SEMIBOLD)
            })
            .hover(|s| s.bg(rgb(0xe5e8df)))
            .child(Self::icon(glyph))
            .child(div().flex_1().child(label))
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(MUTED))
                    .child(count.to_string()),
            )
            .on_click(
                cx.listener(move |this, _, window, cx| this.navigate(filter.clone(), window, cx)),
            )
    }
    fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let live = self.notes.iter().filter(|n| !n.trashed).count();
        let pin = self.notes.iter().filter(|n| !n.trashed && n.pinned).count();
        div()
            .w(px(218.))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .bg(rgb(SIDE))
            .border_r_1()
            .border_color(rgb(LINE))
            .child(
                div()
                    .h(px(76.))
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_6()
                    .child(
                        div()
                            .size(px(32.))
                            .rounded(px(10.))
                            .bg(rgb(GREEN))
                            .text_color(rgb(0xffffff))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(Self::icon(Glyph::Leaf)),
                    )
                    .child(
                        div()
                            .text_size(px(25.))
                            .font_family("Georgia")
                            .child("folio"),
                    )
                    .child(
                        div()
                            .pt_2()
                            .text_size(px(9.))
                            .text_color(rgb(MUTED))
                            .child("NOTES"),
                    ),
            )
            .child(
                div().px_4().pb_6().child(
                    div()
                        .id("new-note")
                        .role(Role::Button)
                        .aria_label("New note")
                        .h(px(38.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .rounded(px(7.))
                        .bg(rgb(GREEN))
                        .text_color(rgb(0xffffff))
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .cursor_pointer()
                        .hover(|s| s.bg(rgb(0x285e48)))
                        .child(Self::icon(Glyph::Plus))
                        .child("New note")
                        .child(
                            div()
                                .ml_4()
                                .text_size(px(10.))
                                .text_color(rgb(0xb6d1c2))
                                .child("⌘ N"),
                        )
                        .on_click(cx.listener(|this, _, window, cx| this.new_note(window, cx))),
                ),
            )
            .child(
                div()
                    .px_3()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(self.nav("all", Glyph::Files, "All notes", Filter::All, live, cx))
                    .child(self.nav("pinned", Glyph::Pin, "Pinned", Filter::Pinned, pin, cx)),
            )
            .child(
                div()
                    .px_6()
                    .pt_8()
                    .pb_3()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(10.))
                    .text_color(rgb(MUTED))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("NOTEBOOKS")
                    .child(
                        Self::tool("add-notebook", Glyph::Plus, "Create notebook").on_click(
                            cx.listener(|this, _, window, cx| {
                                this.new_notebook = true;
                                this.notebook_name.update(cx, |s, cx| {
                                    s.set_value("", window, cx);
                                    s.focus(window, cx)
                                });
                                cx.notify();
                            }),
                        ),
                    ),
            )
            .child(
                div()
                    .id("notebook-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_3()
                    .children(self.notebooks.iter().enumerate().map(|(i, name)| {
                        let count = self
                            .notes
                            .iter()
                            .filter(|n| !n.trashed && &n.notebook == name)
                            .count();
                        self.nav(
                            ("notebook", i),
                            Glyph::NotebookPen,
                            name.clone(),
                            Filter::Notebook(name.clone()),
                            count,
                            cx,
                        )
                    })),
            )
            .child(div().px_3().pb_3().child(self.nav(
                "trash",
                Glyph::Trash,
                "Trash",
                Filter::Trash,
                self.notes.iter().filter(|n| n.trashed).count(),
                cx,
            )))
            .child(
                div()
                    .border_t_1()
                    .border_color(rgb(LINE))
                    .p_5()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(px(11.))
                            .text_color(rgb(0x8a9388))
                            .child(div().size(px(5.)).rounded_full().bg(rgb(0x729b77)))
                            .child("A little space for you"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(
                                Self::tool(
                                    "import",
                                    Glyph::Import,
                                    "Import Markdown or Folio database · ⌘⇧I",
                                )
                                .on_click(cx.listener(|this, _, _, cx| this.import(cx))),
                            )
                            .child(
                                Self::tool("help", Glyph::Info, "Keyboard shortcuts").on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.help = !this.help;
                                        cx.notify();
                                    }),
                                ),
                            ),
                    ),
            )
    }
    fn note_list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let ids = self.visible_ids();
        let title = if self.search_ids.is_some() {
            "Search results"
        } else {
            self.filter.title()
        };
        div()
            .w(px(304.))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .bg(rgb(0xf9faf6))
            .border_r_1()
            .border_color(rgb(LINE))
            .child(
                div()
                    .px_5()
                    .pt_6()
                    .pb_4()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(20.))
                                    .font_family("Georgia")
                                    .child(title.to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(MUTED))
                                    .child(ids.len().to_string()),
                            ),
                    )
                    .child(
                        Input::new(&self.search)
                            .aria_label("Search notes")
                            .prefix(Self::icon(Glyph::Search))
                            .suffix(div().text_size(px(10.)).text_color(rgb(MUTED)).child("⌘K"))
                            .small()
                            .h(px(34.))
                            .bg(rgb(0xf0f2eb))
                            .border_color(rgb(0xe4e7dd)),
                    ),
            )
            .child(
                div()
                    .px_5()
                    .pb_3()
                    .text_size(px(10.))
                    .text_color(rgb(MUTED))
                    .child(if self.search_ids.is_some() {
                        "MATCHING TITLE, CONTENT & TAGS"
                    } else {
                        "PINNED FIRST · RECENTLY EDITED"
                    }),
            )
            .child(
                div()
                    .id("notes-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_3()
                    .pb_4()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .when(ids.is_empty(), |s| {
                        s.child(
                            div()
                                .p_5()
                                .pt_12()
                                .text_center()
                                .text_size(px(13.))
                                .text_color(rgb(MUTED))
                                .child(if self.search_ids.is_some() {
                                    "No notes found. Try a different word."
                                } else if self.filter == Filter::Trash {
                                    "A clean slate. No notes in Trash."
                                } else {
                                    "Nothing here yet. Start a fresh note."
                                }),
                        )
                    })
                    .children(
                        ids.iter()
                            .filter_map(|id| self.notes.iter().find(|n| n.id == *id))
                            .map(|note| {
                                let active = Some(note.id) == self.selected;
                                let id = note.id;
                                div()
                                    .id(("note", id as u64))
                                    .role(Role::Button)
                                    .aria_label(note.display_title().to_string())
                                    .p_4()
                                    .rounded(px(9.))
                                    .border_1()
                                    .border_color(rgb(if active { 0xd7dfcf } else { 0xf9faf6 }))
                                    .bg(rgb(if active { 0xeef2e7 } else { 0xf9faf6 }))
                                    .cursor_pointer()
                                    .hover(|s| s.bg(rgb(0xf0f3eb)))
                                    .child(
                                        div()
                                            .flex()
                                            .items_start()
                                            .gap_2()
                                            .mb_2()
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .text_size(px(13.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .line_clamp(2)
                                                    .child(note.display_title().to_string()),
                                            )
                                            .when(note.pinned, |s| {
                                                s.child(
                                                    Self::icon(Glyph::Pin)
                                                        .text_color(rgb(0x829375))
                                                        .size(px(12.)),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .line_height(rems(1.45))
                                            .text_color(rgb(0x8a9186))
                                            .line_clamp(2)
                                            .child(if note.body.is_empty() {
                                                "A new thought starts here…".into()
                                            } else {
                                                note.excerpt()
                                            }),
                                    )
                                    .child(
                                        div()
                                            .mt_4()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .text_size(px(9.))
                                            .text_color(rgb(MUTED))
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap_1()
                                                    .child(
                                                        div().size(px(4.)).rounded_full().bg(rgb(
                                                            notebook_color(&note.notebook),
                                                        )),
                                                    )
                                                    .child(note.notebook.clone()),
                                            )
                                            .child(date_short(note.updated)),
                                    )
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.select(Some(id), window, cx)
                                    }))
                            }),
                    ),
            )
            .child(
                div()
                    .h(px(44.))
                    .border_t_1()
                    .border_color(rgb(LINE))
                    .px_5()
                    .flex()
                    .items_center()
                    .text_size(px(10.))
                    .text_color(rgb(MUTED))
                    .child("Your ideas, always close at hand."),
            )
    }
    fn editor(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let note = self.current();
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .bg(rgb(PAPER))
            .child(
                div()
                    .h(px(65.))
                    .flex_shrink_0()
                    .border_b_1()
                    .border_color(rgb(LINE))
                    .px_6()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(px(11.))
                            .text_color(rgb(MUTED))
                            .child(
                                Self::tool(
                                    "focus",
                                    if self.focus_mode {
                                        Glyph::PanelLeftOpen
                                    } else {
                                        Glyph::PanelLeftClose
                                    },
                                    "Toggle focus mode · ⌘⇧F",
                                )
                                .on_click(cx.listener(
                                    |this, _, window, cx| {
                                        this.focus_mode = !this.focus_mode;
                                        this.focus.focus(window, cx);
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(div().w(px(1.)).h(px(14.)).mx_2().bg(rgb(LINE)))
                            .child(
                                note.map(|n| n.notebook.clone())
                                    .unwrap_or_else(|| "Your workspace".into()),
                            )
                            .child("/")
                            .child("Note"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .when(note.is_some(), |s| {
                                s.child(
                                    div()
                                        .flex()
                                        .gap_1()
                                        .p(px(3.))
                                        .mr_3()
                                        .bg(rgb(0xf0f2eb))
                                        .rounded(px(7.))
                                        .child(
                                            Button::new("write")
                                                .ghost()
                                                .small()
                                                .label("Write")
                                                .when(!self.read_mode, |s| {
                                                    s.bg(rgb(PAPER)).shadow_sm()
                                                })
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.read_mode = true;
                                                    this.toggle_read(window, cx);
                                                })),
                                        )
                                        .child(
                                            Button::new("read")
                                                .ghost()
                                                .small()
                                                .label("Read")
                                                .when(self.read_mode, |s| {
                                                    s.bg(rgb(PAPER)).shadow_sm()
                                                })
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.read_mode = false;
                                                    this.toggle_read(window, cx);
                                                })),
                                        ),
                                )
                                .child(
                                    Self::tool("pin", Glyph::Pin, "Pin or unpin note")
                                        .when(note.is_some_and(|n| n.pinned), |s| {
                                            s.text_color(rgb(GREEN)).bg(rgb(0xeaf0e4))
                                        })
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.mutate(|n| n.pinned = !n.pinned, cx)
                                        })),
                                )
                                .child(
                                    Self::tool("export", Glyph::Download, "Export Markdown · ⌘⇧S")
                                        .on_click(cx.listener(|this, _, _, cx| this.export(cx))),
                                )
                                .child(
                                    Self::tool(
                                        "trash-note",
                                        if note.is_some_and(|n| n.trashed) {
                                            Glyph::ArchiveRestore
                                        } else {
                                            Glyph::Trash
                                        },
                                        if note.is_some_and(|n| n.trashed) {
                                            "Restore note"
                                        } else {
                                            "Move to Trash"
                                        },
                                    )
                                    .on_click(cx.listener(
                                        |this, _, window, cx| this.toggle_trash(window, cx),
                                    )),
                                )
                            }),
                    ),
            )
            .when_some(note, |s, n| {
                s.when(n.trashed, |s| {
                    s.child(
                        div()
                            .px_8()
                            .py_3()
                            .bg(rgb(0xf7eee0))
                            .text_size(px(12.))
                            .text_color(rgb(0x9b7943))
                            .child("This note is in Trash. Restore it to continue writing."),
                    )
                })
                .child(
                    div()
                        .id("document-scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .child(
                            div()
                                .w_full()
                                .max_w(px(810.))
                                .mx_auto()
                                .px(px(54.))
                                .pt(px(42.))
                                .pb(px(50.))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .mb_5()
                                        .text_size(px(10.))
                                        .text_color(rgb(MUTED))
                                        .child(Self::icon(Glyph::CalendarDays).size(px(12.)))
                                        .child(date_long(n.updated))
                                        .child("  ·  ")
                                        .child(format!(
                                            "{} min read",
                                            n.words().div_ceil(200).max(1)
                                        )),
                                )
                                .child(
                                    // Input::h only sizes multiline inputs. Set the outer style
                                    // explicitly, and give the 32px serif glyphs a full line box.
                                    Styled::h(
                                        Input::new(&self.title)
                                            .aria_label("Note title")
                                            .appearance(false)
                                            .disabled(n.trashed),
                                        px(58.),
                                    )
                                    .flex_shrink_0()
                                    .text_size(px(32.))
                                    .line_height(px(44.))
                                    .font_family("Georgia")
                                    .text_color(rgb(INK))
                                    .py_0()
                                    .px_0(),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .mt_4()
                                        .mb_5()
                                        .child(
                                            Button::new("move-note")
                                                .ghost()
                                                .small()
                                                .icon(Self::icon(Glyph::NotebookPen).size(px(13.)))
                                                .label(n.notebook.clone())
                                                .text_size(px(10.))
                                                .bg(rgb(0xf1f3eb))
                                                .text_color(rgb(0x6f8364))
                                                .disabled(n.trashed)
                                                .tooltip("Move to another notebook")
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.moving = !this.moving;
                                                    cx.notify();
                                                })),
                                        )
                                        .child(
                                            Self::icon(Glyph::Hash)
                                                .size(px(12.))
                                                .text_color(rgb(MUTED)),
                                        )
                                        .child(
                                            Input::new(&self.tags)
                                                .aria_label("Note tags")
                                                .appearance(false)
                                                .disabled(n.trashed)
                                                .small()
                                                .text_size(px(10.))
                                                .text_color(rgb(MUTED))
                                                .flex_1(),
                                        ),
                                )
                                .when(self.moving, |s| {
                                    s.child(div().mb_4().flex().flex_wrap().gap_2().children(
                                        self.notebooks.iter().enumerate().map(|(i, name)| {
                                            let name = name.clone();
                                            Button::new(("move-to", i))
                                                .small()
                                                .label(name.clone())
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.mutate(|n| n.notebook = name.clone(), cx);
                                                    this.moving = false;
                                                    cx.notify();
                                                }))
                                        }),
                                    ))
                                })
                                .child(div().h(px(1.)).w_full().bg(rgb(LINE)).mb_7())
                                .when(self.read_mode, |s| {
                                    s.child(
                                        TextView::markdown(
                                            ("markdown", n.id as u64),
                                            if n.body.is_empty() {
                                                "*A blank page. Switch to Write and make it yours.*"
                                                    .to_string()
                                            } else {
                                                n.body.clone()
                                            },
                                        )
                                        .selectable(true)
                                        .scrollable(false)
                                        .text_size(px(15.))
                                        .line_height(rems(1.8))
                                        .text_color(rgb(0x5c665c))
                                        .style(
                                            TextViewStyle::default()
                                                .paragraph_gap(rems(1.2))
                                                .heading_font_size(|level, _| {
                                                    px(match level {
                                                        1 => 28.,
                                                        2 => 22.,
                                                        3 => 18.,
                                                        _ => 16.,
                                                    })
                                                }),
                                        ),
                                    )
                                })
                                .when(!self.read_mode, |s| {
                                    s.child(
                                        div()
                                            .mb_5()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .text_size(px(10.))
                                            .text_color(rgb(MUTED))
                                            .child("MARKDOWN")
                                            .child("⌘E to read"),
                                    )
                                    .child(
                                        Textarea::new(&self.body)
                                            .aria_label("Note content")
                                            .appearance(false)
                                            .bordered(false)
                                            .readonly(n.trashed)
                                            .text_size(px(15.))
                                            .line_height(rems(1.8))
                                            .text_color(rgb(0x4f5e52)),
                                    )
                                }),
                        ),
                )
                .child(
                    div()
                        .h(px(44.))
                        .flex_shrink_0()
                        .border_t_1()
                        .border_color(rgb(LINE))
                        .px_6()
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_size(px(10.))
                        .text_color(rgb(MUTED))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    Self::icon(if self.error.is_some() {
                                        Glyph::CircleAlert
                                    } else {
                                        Glyph::Check
                                    })
                                    .size(px(12.))
                                    .text_color(rgb(
                                        if self.error.is_some() {
                                            0xb34f42
                                        } else {
                                            0x86a17c
                                        },
                                    )),
                                )
                                .child(if self.error.is_some() {
                                    "Save needs attention".to_string()
                                } else {
                                    self.status
                                        .clone()
                                        .unwrap_or_else(|| "All changes saved on this Mac".into())
                                }),
                        )
                        .child(format!(
                            "{} words   ·   {} characters",
                            n.words(),
                            n.body.chars().count()
                        )),
                )
            })
            .when(note.is_none(), |s| {
                s.child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap_4()
                        .text_color(rgb(MUTED))
                        .child(
                            div()
                                .size(px(64.))
                                .rounded(px(20.))
                                .bg(rgb(0xf0f3e9))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_color(rgb(0x8b9f7a))
                                .child(Self::icon(Glyph::NotebookPen).size(px(26.))),
                        )
                        .child(
                            div()
                                .font_family("Georgia")
                                .text_size(px(28.))
                                .text_color(rgb(INK))
                                .child("Room for a new thought"),
                        )
                        .child(
                            div()
                                .text_size(px(13.))
                                .child("Pick a note, or begin with a blank page."),
                        )
                        .child(
                            Button::new("empty-new")
                                .label("Create a note  ⌘N")
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.new_note(window, cx)),
                                ),
                        ),
                )
            })
    }
    fn overlay(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .absolute()
            .inset_0()
            .bg(rgba(0x26352b55))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(px(430.))
                    .p_8()
                    .rounded(px(16.))
                    .bg(rgb(PAPER))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap_5()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().font_family("Georgia").text_size(px(25.)).child(
                                if self.new_notebook {
                                    "A new notebook"
                                } else {
                                    "Make yourself at home"
                                },
                            ))
                            .child(Self::tool("close-overlay", Glyph::X, "Close").on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.new_notebook = false;
                                    this.help = false;
                                    cx.notify();
                                }),
                            )),
                    )
                    .when(self.new_notebook, |s| {
                        s.child(
                            div()
                                .text_size(px(13.))
                                .text_color(rgb(MUTED))
                                .child("Give a corner of your mind its own place."),
                        )
                        .child(Input::new(&self.notebook_name))
                        .child(
                            Button::new("create-notebook")
                                .primary()
                                .label("Create notebook")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.create_notebook(window, cx)
                                })),
                        )
                    })
                    .when(self.help, |s| {
                        s.children(
                            [
                                ("New note", "⌘ N"),
                                ("Find a note", "⌘ K"),
                                ("Write / Read", "⌘ E"),
                                ("Focus mode", "⌘ ⇧ F"),
                                ("Import Markdown / database", "⌘ ⇧ I"),
                                ("Export Markdown", "⌘ ⇧ S"),
                            ]
                            .into_iter()
                            .map(|(label, key)| {
                                div()
                                    .flex()
                                    .justify_between()
                                    .text_size(px(13.))
                                    .child(label)
                                    .child(div().text_color(rgb(MUTED)).child(key))
                            }),
                        )
                        .child(
                            div()
                                .pt_4()
                                .border_t_1()
                                .border_color(rgb(LINE))
                                .text_size(px(11.))
                                .text_color(rgb(MUTED))
                                .child(
                                    "Folio · Built with Rust & GPUI\nYour notes stay on this Mac.",
                                ),
                        )
                    }),
            )
    }
}
impl Render for Folio {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("folio")
            .track_focus(&self.focus)
            .key_context("Folio")
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .font_family(".SystemUIFont")
            .text_color(rgb(INK))
            .bg(rgb(PAPER))
            .on_action(cx.listener(|this, _: &NewNote, window, cx| this.new_note(window, cx)))
            .on_action(cx.listener(|this, _: &FindNote, window, cx| this.find(window, cx)))
            .on_action(cx.listener(|this, _: &ToggleRead, window, cx| this.toggle_read(window, cx)))
            .on_action(cx.listener(|this, _: &ToggleFocus, window, cx| {
                this.focus_mode = !this.focus_mode;
                this.focus.focus(window, cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ImportFiles, _, cx| this.import(cx)))
            .on_action(cx.listener(|this, _: &ExportNote, _, cx| this.export(cx)))
            .child(
                div()
                    .h(px(30.))
                    .flex_shrink_0()
                    .bg(rgb(SIDE))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(10.))
                    .text_color(rgb(0x92998d))
                    .child("F O L I O   /   A PLACE TO THINK"),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .when(!self.focus_mode, |s| {
                        s.child(self.sidebar(cx)).child(self.note_list(cx))
                    })
                    .child(self.editor(cx)),
            )
            .when(self.new_notebook || self.help, |s| {
                s.child(self.overlay(cx))
            })
            .when_some(self.error.clone(), |s, error| {
                s.child(
                    div()
                        .absolute()
                        .bottom_12()
                        .left_4()
                        .right_4()
                        .p_4()
                        .bg(rgb(0xffe9df))
                        .text_color(rgb(0x9d422f))
                        .rounded_lg()
                        .shadow_md()
                        .text_size(px(12.))
                        .child(error),
                )
            })
    }
}
