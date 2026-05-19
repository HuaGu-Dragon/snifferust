use std::rc::Rc;

use futures::channel::oneshot;
use gpui::{
    AnyElement, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    Styled, TextAlign, Window, div, prelude::FluentBuilder, px,
};
use gpui_component::{
    ActiveTheme, IconName, Sizable, Size, StyleSized, StyledExt, WindowExt,
    button::Button,
    h_flex,
    notification::NotificationType,
    resizable::{h_resizable, resizable_panel, v_resizable},
    select::{SearchableVec, Select, SelectEvent, SelectState},
    table::{Column, DataTable, TableDelegate, TableState},
    v_flex,
};

use crate::{
    iface::{Interface, get_ifaces},
    list::{HexViewer, ITEM_SIZE},
    socket::capture,
};

#[derive(Clone)]
pub struct Data {
    pub id: usize,
    pub time: String,
    pub source_ip: String,
    pub destination_ip: String,
    pub protocol: String,
    pub source_port: String,
    pub destination_port: String,
    pub length: usize,
    pub raw: Vec<u8>,
}

pub struct Table {
    pub data: Vec<Data>,
    columns: Vec<Column>,
}

impl Table {
    pub fn new() -> Self {
        Self {
            data: vec![],
            columns: vec![
                Column::new("id", "#").fixed_left().text_center().width(40.),
                Column::new("time", "Time")
                    .fixed_left()
                    .text_center()
                    .width(150.)
                    .sortable(),
                Column::new("source_ip", "Source IP")
                    .fixed_left()
                    .text_right()
                    .width(250.),
                Column::new("destination_ip", "Destination IP")
                    .fixed_left()
                    .text_right()
                    .width(250.),
                Column::new("protocol", "Protocol")
                    .p_0()
                    .fixed_left()
                    .text_center()
                    .width(150.)
                    .sortable(),
                Column::new("source_port", "Source Port")
                    .fixed_left()
                    .text_center()
                    .width(180.),
                Column::new("destination_port", "Destination Port")
                    .fixed_left()
                    .text_center()
                    .width(180.),
                Column::new("length", "Length")
                    .fixed_left()
                    .text_right()
                    .width(100.),
            ],
        }
    }

    fn render_value_cell(&self, col: &Column, protocol: &str, cx: &mut App) -> AnyElement {
        let this = div()
            .h_full()
            .table_cell_size(Size::Large)
            .child(protocol.to_string());

        let this = match protocol {
            "TCP" => this
                .text_color(cx.theme().green)
                .bg(cx.theme().green_light.alpha(0.05)),
            "UDP" => this
                .text_color(cx.theme().blue)
                .bg(cx.theme().blue_light.alpha(0.05)),
            "ICMP" => this
                .text_color(cx.theme().yellow)
                .bg(cx.theme().yellow_light.alpha(0.05)),
            _ => this
                .text_color(cx.theme().magenta)
                .bg(cx.theme().magenta_light.alpha(0.05)),
        };

        this.when(col.align == TextAlign::Right, |this| {
            this.h_flex().justify_end()
        })
        .into_any_element()
    }
}

impl Default for Table {
    fn default() -> Self {
        Self::new()
    }
}

impl TableDelegate for Table {
    fn columns_count(&self, _cx: &gpui::App) -> usize {
        self.columns.len()
    }

    fn rows_count(&self, _cx: &gpui::App) -> usize {
        self.data.len()
    }

    fn column(&self, col_ix: usize, _cx: &gpui::App) -> Column {
        self.columns[col_ix].clone()
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _window: &mut gpui::Window,
        cx: &mut gpui::Context<gpui_component::table::TableState<Self>>,
    ) -> impl gpui::IntoElement {
        let data = &self.data[row_ix];
        let col = &self.columns[col_ix];

        match col.key.as_ref() {
            "id" => data.id.to_string().into_any_element(),
            "time" => data.time.clone().into_any_element(),
            "source_ip" => data.source_ip.clone().into_any_element(),
            "destination_ip" => data.destination_ip.clone().into_any_element(),
            "protocol" => self.render_value_cell(col, &data.protocol, cx),
            "source_port" => data.source_port.clone().into_any_element(),
            "destination_port" => data.destination_port.clone().into_any_element(),
            "length" => data.length.to_string().into_any_element(),
            _ => "".to_string().into_any_element(),
        }
    }

    fn perform_sort(
        &mut self,
        col_ix: usize,
        sort: gpui_component::table::ColumnSort,
        _window: &mut Window,
        _cx: &mut Context<TableState<Self>>,
    ) {
        let col = &self.columns[col_ix];

        match col.key.as_ref() {
            "time" => match sort {
                gpui_component::table::ColumnSort::Default => {
                    self.data.sort_unstable_by_key(|d| d.id)
                }
                gpui_component::table::ColumnSort::Ascending => {
                    self.data.sort_by(|a, b| a.time.cmp(&b.time))
                }
                gpui_component::table::ColumnSort::Descending => {
                    self.data.sort_by(|a, b| b.time.cmp(&a.time))
                }
            },
            "protocol" => match sort {
                gpui_component::table::ColumnSort::Default => {
                    self.data.sort_unstable_by_key(|d| d.id)
                }
                gpui_component::table::ColumnSort::Ascending => {
                    self.data.sort_by(|a, b| a.protocol.cmp(&b.protocol))
                }
                gpui_component::table::ColumnSort::Descending => {
                    self.data.sort_by(|a, b| b.protocol.cmp(&a.protocol))
                }
            },
            _ => {}
        }
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let col = self.column(col_ix, cx);

        div()
            .child(col.name.clone())
            .when(col_ix >= 2, |this| this.table_cell_size(Size::Large))
            .when(col.align == TextAlign::Center, |this| {
                this.h_flex().w_full().justify_center()
            })
            .when(col.align == TextAlign::Right, |this| {
                this.h_flex().w_full().justify_end()
            })
    }
}

pub struct TableView {
    pub table: Entity<TableState<Table>>,
    select: Entity<SelectState<SearchableVec<Interface>>>,
    hex_viewer: Entity<HexViewer>,
    pub form_popover_open: bool,
    pub is_running: bool,
    listenning: Option<Interface>,
    cancel: Option<oneshot::Sender<()>>,
    pub selected_row: Option<usize>,
}

impl TableView {
    pub fn new(window: &mut Window, cx: &mut App) -> Entity<Self> {
        let table = cx.new(|cx| TableState::new(Table::new(), window, cx).row_selectable(true));
        let ifaces = get_ifaces();

        let iface_select = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(ifaces.collect::<Vec<_>>()),
                None,
                window,
                cx,
            )
            .searchable(true)
        });

        cx.new(|cx| {
            cx.subscribe_in(&iface_select, window, Self::on_select)
                .detach();

            cx.subscribe_in(
                &table,
                window,
                |this, _table, event, _window, cx| match event {
                    gpui_component::table::TableEvent::SelectRow(idx) => {
                        this.selected_row = Some(*idx);
                        let items = this.table.read(cx).delegate().data[*idx].raw.clone();
                        let pkg_size = this.table.read(cx).delegate().data[*idx].length;
                        this.hex_viewer.update(cx, |this, cx| {
                            this.item_sizes = Rc::new(vec![
                                ITEM_SIZE;
                                (items.len() + this.columns_count)
                                    / this.columns_count
                            ]);

                            this.items = Rc::new(items);
                            this.pkg_size = pkg_size;
                            cx.notify();
                        });
                        cx.notify();
                    }
                    gpui_component::table::TableEvent::ClearSelection => {
                        this.selected_row = None;
                        this.hex_viewer.update(cx, |this, cx| {
                            this.items = Rc::new(Vec::new());
                            this.item_sizes = Rc::new(Vec::new());
                            this.pkg_size = 0;
                            cx.notify();
                        });
                        cx.notify();
                    }
                    _ => {}
                },
            )
            .detach();

            let hex_viewer = HexViewer::view(cx);

            Self {
                table,
                hex_viewer,
                select: iface_select,
                form_popover_open: false,
                is_running: false,
                listenning: None,
                cancel: None,
                selected_row: None,
            }
        })
    }

    fn on_select(
        &mut self,
        _: &Entity<SelectState<SearchableVec<Interface>>>,
        event: &SelectEvent<SearchableVec<Interface>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            SelectEvent::Confirm(iface) => {
                self.listenning = iface.clone();
                cx.notify();
            }
        }
    }

    fn change_state(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_running {
            if let Some(ref iface) = self.listenning {
                let iface = iface.clone();
                let (tx, mut rx) = futures::channel::mpsc::unbounded();
                let (tx_cancel, rx_cancel) = oneshot::channel();

                match capture(
                    iface,
                    tx,
                    self.table.read(cx).delegate().data.len(),
                    rx_cancel,
                ) {
                    Ok(_) => {
                        self.cancel = Some(tx_cancel);
                        cx.spawn(async move |this, cx| {
                            while let Ok(data) = rx.recv().await {
                                let _ = this.update(cx, |this, cx| {
                                    this.table.update(cx, |this, cx| {
                                        this.delegate_mut().data.push(data);
                                        cx.notify();
                                    });
                                });
                            }
                        })
                        .detach();
                        self.is_running = true;
                        window.push_notification((NotificationType::Success, "Start capture"), cx)
                    }
                    Err(e) => window.push_notification((NotificationType::Error, e), cx),
                }
            }
        } else {
            self.cancel.take().map(|c| c.send(()));
            // let handle = self.handle.take().unwrap();
            self.is_running = false;
        }
        cx.notify();
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        self.table.update(cx, |this, cx| {
            this.clear_selection(cx);
            this.delegate_mut().data.clear();
        });
        cx.notify();
    }
}

impl Render for TableView {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        let table = self.table.read(cx).delegate();
        let data = if let Some(index) = self.selected_row {
            &table.data[index]
        } else {
            &Data {
                id: 0,
                time: String::new(),
                source_ip: String::new(),
                destination_ip: String::new(),
                protocol: String::new(),
                source_port: String::new(),
                destination_port: String::new(),
                length: 0,
                raw: Vec::new(),
            }
        };

        div().size_full().child(
            v_resizable("vertical-layout")
                .child(
                    v_flex()
                        .size_full()
                        .p_6()
                        .text_lg()
                        .gap_6()
                        .child(
                            h_flex()
                                .overflow_x_hidden()
                                .gap_4()
                                .items_center()
                                .justify_between()
                                .child(
                                    h_flex()
                                        .gap_6()
                                        .child("Network Interface: ")
                                        .child(
                                            Select::new(&self.select)
                                                .icon(IconName::Search)
                                                .w(px(320.))
                                                .menu_width(px(400.))
                                                .placeholder("Choose Interface")
                                                .overflow_x_hidden()
                                                .disabled(self.is_running),
                                        )
                                        .child(
                                            Button::new("start_btn")
                                                .icon(if self.is_running {
                                                    IconName::Pause
                                                } else {
                                                    IconName::Play
                                                })
                                                .label(if self.is_running {
                                                    "Stop"
                                                } else {
                                                    "Start"
                                                })
                                                .on_click(cx.listener(|this, _ev, window, cx| {
                                                    this.change_state(window, cx)
                                                })),
                                        ),
                                )
                                .child(
                                    Button::new("clear_btn")
                                        .icon(IconName::Undo)
                                        .label("Clear")
                                        .on_click(
                                            cx.listener(|this, _ev, _window, cx| this.clear(cx)),
                                        ),
                                ),
                        )
                        .child(
                            DataTable::new(&self.table)
                                .stripe(true)
                                .scrollbar_visible(true, true)
                                .with_size(Size::Large),
                        )
                        .into_any_element(),
                )
                .child(
                    resizable_panel().size_range(px(100.)..px(400.)).child(
                        h_resizable("h_resizable")
                            .child(
                                v_flex()
                                    .p_4()
                                    .gap_4()
                                    .when(self.selected_row.is_none(), |d| d.invisible())
                                    .child("Information:")
                                    .child(SharedString::new(format!("Package #{}", data.id)))
                                    .child(
                                        v_flex()
                                            .child("====== Network Layer ======")
                                            .child(SharedString::new(format!(
                                                "Source IP: {}",
                                                data.source_ip
                                            )))
                                            .child(SharedString::new(format!(
                                                "Destination IP: {}",
                                                data.destination_ip
                                            )))
                                            .child(SharedString::new(format!(
                                                "Protocol: {}",
                                                data.protocol
                                            )))
                                            .child(SharedString::new(format!(
                                                "Length: {}",
                                                data.length
                                            ))),
                                    )
                                    .child(
                                        v_flex()
                                            .when(
                                                !data.protocol.eq("TCP")
                                                    && !data.protocol.eq("UDP"),
                                                |d| d.invisible(),
                                            )
                                            .child("====== Transport Layer ======")
                                            .child(SharedString::new(format!(
                                                "Source port: {}",
                                                data.source_port
                                            )))
                                            .child(SharedString::new(format!(
                                                "Destination port: {}",
                                                data.destination_port
                                            ))),
                                    )
                                    .into_any_element(),
                            )
                            .child(self.hex_viewer.clone().into_any_element()),
                    ),
                ),
        )
    }
}
