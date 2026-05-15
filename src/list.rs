use std::{ops::Range, rc::Rc};

use gpui::{
    App, AppContext, Context, Div, Entity, FocusHandle, Focusable, InteractiveElement,
    ParentElement, Pixels, Render, SharedString, Size, Styled, div, px, size,
};
use gpui_component::{
    ActiveTheme, VirtualListScrollHandle, h_flex,
    scroll::{ScrollableElement, ScrollbarAxis},
    v_flex, v_virtual_list,
};

use crate::table::TableView;

pub struct HexViewer {
    focus_handle: FocusHandle,
    scroll_handle: VirtualListScrollHandle,
    parent: Entity<TableView>,
    columns_count: usize,
    visible_range: Range<usize>,
}

const ITEM_SIZE: Size<Pixels> = size(px(30.), px(30.));

impl HexViewer {
    pub fn new(parent: Entity<TableView>, cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            scroll_handle: VirtualListScrollHandle::new(),
            parent,
            columns_count: 16,
            visible_range: 0..0,
        }
    }

    pub fn view(parent: Entity<TableView>, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(parent, cx))
    }
}

impl Focusable for HexViewer {
    fn focus_handle(&self, _: &gpui::App) -> gpui::FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for HexViewer {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) -> impl gpui::prelude::IntoElement {
        let columns_count = self.columns_count;
        let parent = self.parent.read(cx);
        let table = parent.table.read(cx).delegate();
        let (data, pkg_size) = if let Some(idx) = parent.selected_row {
            (table.data[idx].raw.clone(), table.data[idx].length)
        } else {
            (vec![], 0)
        };

        fn render_item(id: usize, pkg_size: usize, data: u8, cx: &mut Context<HexViewer>) -> Div {
            div()
                .flex()
                .h_full()
                .items_center()
                .justify_center()
                .text_sm()
                .child(format!("{:02x}", data))
                .w(ITEM_SIZE.width)
                .h(ITEM_SIZE.height)
                .text_color(if id < pkg_size {
                    cx.theme().accent_foreground
                } else {
                    cx.theme().muted_foreground
                })
            // .bg(cx.theme().secondary)
        }

        fn render_ascii(data: u8, cx: &mut Context<HexViewer>) -> Div {
            div()
                .flex()
                .h_full()
                .items_center()
                .justify_center()
                .text_xs()
                .child(if data.is_ascii_graphic() {
                    format!("{}", data as char)
                } else {
                    ".".to_string()
                })
                .w(px(5.))
                .h(px(5.))
                .text_color(cx.theme().primary)
        }

        v_flex()
            .id("list")
            .relative()
            .size_full()
            .child(
                v_virtual_list(
                    cx.entity().clone(),
                    "items",
                    Rc::new(vec![ITEM_SIZE; data.len()]),
                    move |story, visible_range, _, cx| {
                        story.visible_range = visible_range.clone();

                        visible_range
                            .map(|row| {
                                h_flex()
                                    .gap_1()
                                    .items_center()
                                    .child(if data.len() <= row * columns_count {
                                        SharedString::new_static("")
                                    } else {
                                        SharedString::new(format!("{:04x}  ", row * columns_count))
                                    })
                                    .child(
                                        h_flex()
                                            .children(
                                                data.get(
                                                    row * columns_count
                                                        ..((row + 1) * columns_count)
                                                            .min(data.len()),
                                                )
                                                .unwrap_or_default()
                                                .iter()
                                                .enumerate()
                                                .map(|(idx, d)| {
                                                    render_item(
                                                        row * columns_count + idx,
                                                        pkg_size,
                                                        *d,
                                                        cx,
                                                    )
                                                }),
                                            )
                                            .w(ITEM_SIZE.width * 16),
                                    )
                                    .children(
                                        data.get(
                                            row * columns_count
                                                ..((row + 1) * columns_count).min(data.len()),
                                        )
                                        .unwrap_or_default()
                                        .iter()
                                        .map(|d| render_ascii(*d, cx)),
                                    )
                            })
                            .collect()
                    },
                )
                .track_scroll(&self.scroll_handle)
                .p_4()
                .border_1()
                .border_color(cx.theme().border)
                .gap_1(),
            )
            .scrollbar(&self.scroll_handle, ScrollbarAxis::Both)
    }
}
