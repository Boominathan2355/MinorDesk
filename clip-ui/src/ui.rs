use gtk::prelude::*;
use libadwaita::prelude::*;
use libadwaita::MessageDialog;
use gtk::{Application, Box, Orientation, Label, ScrolledWindow, Entry, Button, ListBox, ListBoxRow};
use shared::{Request, Response, ClipboardItem};
use crate::client::Client;
use std::sync::Arc;
use tokio::runtime::Runtime;
use tokio::sync::mpsc;
use std::cell::RefCell;
use chrono::{Utc, DateTime};

pub struct ClipboardUi {
    app: Application,
    tx: mpsc::Sender<()>,
}

impl ClipboardUi {
    pub fn new(_runtime: Arc<Runtime>, tx: mpsc::Sender<()>) -> Self {
        let app = Application::builder()
            .application_id("com.clip.Ui")
            .build();

        Self { app, tx }
    }

    pub fn run(&self, rx: mpsc::Receiver<()>) {
        let rx_cell = RefCell::new(Some(rx));
        let tx_signal = self.tx.clone();
        
        self.app.connect_activate(move |app| {
            println!("[UI] connect_activate triggered");
            
            let mut rx = match rx_cell.borrow_mut().take() {
                Some(r) => r,
                None => {
                    println!("[UI] Already running. Signaling existing instance...");
                    let _ = tx_signal.blocking_send(());
                    return;
                }
            };

            let window = libadwaita::Window::builder()
                .application(app)
                .title("Clip history")
                .default_width(450)
                .default_height(500)
                .hide_on_close(true)
                .build();

            let main_box = Box::new(Orientation::Vertical, 0);
            
            let header_bar = libadwaita::HeaderBar::new();
            header_bar.set_show_end_title_buttons(true);
            
            let btn_hide = Button::from_icon_name("window-popdown-symbolic");
            let win_clone = window.clone();
            btn_hide.set_tooltip_text(Some("Hide to background (Super+Shift+V to show)"));
            btn_hide.connect_clicked(move |_| {
                win_clone.set_visible(false);
            });
            header_bar.pack_start(&btn_hide);

            let btn_help = Button::from_icon_name("help-about-symbolic");
            btn_help.set_tooltip_text(Some("Usage Tips"));
            let win_help = window.clone();
            btn_help.connect_clicked(move |_| {
                let dialog = MessageDialog::builder()
                    .transient_for(&win_help)
                    .heading("How to use Clip")
                    .body("• Everything you copy is saved automatically.\n• Click an item to copy and auto-paste (requires xdotool).\n• Super+Shift+V to show history.\n• Esc to hide the window.")
                    .build();
                dialog.add_response("close", "Close");
                dialog.set_default_response(Some("close"));
                dialog.connect_response(None, move |d: &MessageDialog, _| {
                    d.close();
                });
                dialog.present();
            });
            header_bar.pack_start(&btn_help);

            let btn_clear = Button::from_icon_name("edit-clear-all-symbolic");
            btn_clear.set_tooltip_text(Some("Clear unpinned history"));
            let tx_signal_clear = tx_signal.clone();
            btn_clear.connect_clicked(move |_| {
                let tx = tx_signal_clear.clone();
                glib::spawn_future_local(async move {
                    let _ = Client::send_request(Request::ClearHistory).await;
                    let _ = tx.send(()).await;
                });
            });
            header_bar.pack_end(&btn_clear);

            main_box.append(&header_bar);

            let content_box = Box::new(Orientation::Vertical, 10);
            content_box.set_margin_top(15);
            content_box.set_margin_bottom(15);
            content_box.set_margin_start(15);
            content_box.set_margin_end(15);

            let search_entry = Entry::new();
            search_entry.set_placeholder_text(Some("Search history..."));
            content_box.append(&search_entry);

            let scrolled = ScrolledWindow::builder()
                .hscrollbar_policy(gtk::PolicyType::Never)
                .vscrollbar_policy(gtk::PolicyType::Automatic)
                .propagate_natural_height(true)
                .vexpand(true)
                .build();
            
            let list_box = ListBox::new();
            list_box.set_selection_mode(gtk::SelectionMode::Single);
            list_box.add_css_class("navigation-sidebar");
            
            scrolled.set_child(Some(&list_box));
            content_box.append(&scrolled);
            
            main_box.append(&content_box);
            window.set_content(Some(&main_box));

            // Search logic
            let tx_search = tx_signal.clone();
            search_entry.connect_changed(move |_| {
                let _ = tx_search.blocking_send(());
            });

            // Paste logic
            let win_for_click = window.clone();
            list_box.connect_row_activated(move |lb, row| {
                // Find the first label in the row's child (which is our hbox)
                if let Some(hbox) = row.child().and_downcast::<Box>() {
                    if let Some(vbox) = hbox.first_child().and_downcast::<Box>() {
                        if let Some(label) = vbox.first_child().and_downcast::<Label>() {
                            let content = label.label().to_string();
                            let display = lb.display();
                            let clipboard = display.clipboard();
                            clipboard.set_text(&content);
                            win_for_click.set_visible(false);
                            let _ = std::process::Command::new("xdotool")
                                .args(["key", "ctrl+v"])
                                .spawn();
                        }
                    }
                }
            });
            
            window.connect_close_request(move |win| {
                win.set_visible(false);
                glib::Propagation::Stop
            });

            window.present();

            let window_for_esc = window.clone();
            let key_controller = gtk::EventControllerKey::new();
            key_controller.connect_key_pressed(move |_ctrl, key, _keycode, _state| {
                if key == gtk::gdk::Key::Escape {
                    window_for_esc.set_visible(false);
                }
                glib::Propagation::Stop
            });
            window.add_controller(key_controller);

            // Keep application alive
            let _guard = app.hold();
            
            let window_clone = window.clone();
            let list_box_clone = list_box.clone();
            let search_entry_clone = search_entry.clone();
            let tx_refresh = tx_signal.clone();
            
            glib::spawn_future_local(async move {
                while let Some(_) = rx.recv().await {
                    let query = search_entry_clone.text().to_string();
                    let query_opt = if query.is_empty() { None } else { Some(query) };
                    
                    let history = match Client::send_request(Request::GetHistory { limit: 50, query: query_opt }).await {
                        Ok(Response::History(h)) => h,
                        _ => Vec::new(),
                    };

                    while let Some(child) = list_box_clone.first_child() {
                        list_box_clone.remove(&child);
                    }

                    if history.is_empty() {
                        let label = Label::builder()
                            .label("No history found.")
                            .margin_top(20)
                            .css_classes(["dim-label"])
                            .build();
                        list_box_clone.append(&label);
                    } else {
                        for item in history {
                            let tx = tx_refresh.clone();
                            let row = create_row(item, tx);
                            list_box_clone.append(&row);
                        }
                    }

                    window_clone.set_visible(true);
                    window_clone.present();
                    search_entry_clone.grab_focus();
                }
            });
        });

        self.app.run();
    }
}

fn create_row(item: ClipboardItem, tx: mpsc::Sender<()>) -> ListBoxRow {
    let row = ListBoxRow::new();
    let hbox = Box::new(Orientation::Horizontal, 10);
    hbox.set_margin_start(10);
    hbox.set_margin_end(10);
    hbox.set_margin_top(8);
    hbox.set_margin_bottom(8);

    let content_vbox = Box::new(Orientation::Vertical, 2);
    content_vbox.set_hexpand(true);

    let content_text = item.content.as_deref().unwrap_or("[No Content]");
    let label = Label::builder()
        .label(content_text)
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build();
    content_vbox.append(&label);

    let info_hbox = Box::new(Orientation::Horizontal, 5);
    let time_label = Label::builder()
        .label(&relative_time(item.created_at))
        .xalign(0.0)
        .css_classes(["dim-label", "caption"])
        .build();
    info_hbox.append(&time_label);

    if item.is_pinned {
        let pin_icon = gtk::Image::from_icon_name("pin-symbolic");
        pin_icon.add_css_class("dim-label");
        info_hbox.append(&pin_icon);
    }

    content_vbox.append(&info_hbox);
    hbox.append(&content_vbox);

    let actions_hbox = Box::new(Orientation::Horizontal, 5);
    
    let pin_btn = Button::builder()
        .icon_name(if item.is_pinned { "pin-checked-symbolic" } else { "pin-symbolic" })
        .css_classes(["flat"])
        .tooltip_text(if item.is_pinned { "Unpin" } else { "Pin" })
        .build();
    
    let item_id = item.id.unwrap_or(0);
    let is_pinned = item.is_pinned;
    let tx_pin = tx.clone();
    pin_btn.connect_clicked(move |_| {
        let tx = tx_pin.clone();
        glib::spawn_future_local(async move {
            let _ = Client::send_request(Request::SetPinned { id: item_id, pinned: !is_pinned }).await;
            let _ = tx.send(()).await;
        });
    });
    actions_hbox.append(&pin_btn);

    let del_btn = Button::builder()
        .icon_name("user-trash-symbolic")
        .css_classes(["flat", "error"])
        .tooltip_text("Delete")
        .build();
    let tx_del = tx.clone();
    del_btn.connect_clicked(move |_| {
        let tx = tx_del.clone();
        glib::spawn_future_local(async move {
            let _ = Client::send_request(Request::DeleteItem { id: item_id }).await;
            let _ = tx.send(()).await;
        });
    });
    actions_hbox.append(&del_btn);

    hbox.append(&actions_hbox);
    row.set_child(Some(&hbox));
    
    row
}

fn relative_time(time: DateTime<Utc>) -> String {
    let now = Utc::now();
    let diff = now.signed_duration_since(time);

    if diff.num_seconds() < 60 {
        "just now".to_string()
    } else if diff.num_minutes() < 60 {
        format!("{}m ago", diff.num_minutes())
    } else if diff.num_hours() < 24 {
        format!("{}h ago", diff.num_hours())
    } else {
        format!("{}d ago", diff.num_days())
    }
}

