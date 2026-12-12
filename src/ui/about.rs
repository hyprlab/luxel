//! The About window.

use adw::prelude::*;

use super::open_uri;
use super::release_notes::release_notes_page;

/// The About window's width; its height follows the page (see `about_height`).
const ABOUT_WIDTH: i32 = 460;

/// A heading over one of the About page's lists.
fn section_heading(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.add_css_class("heading");
    label.set_halign(gtk::Align::Start);
    label.set_margin_top(20);
    label.set_margin_bottom(6);
    label
}

/// The icon, the name and the version chip.
fn about_identity(page: &gtk::Box) {
    let icon = gtk::Image::from_icon_name(crate::APP_ID);
    icon.set_pixel_size(96);
    icon.set_margin_bottom(10);
    page.append(&icon);

    let name = gtk::Label::new(Some("Luxel"));
    name.add_css_class("title-1");
    page.append(&name);

    let version = gtk::Label::new(Some(env!("CARGO_PKG_VERSION")));
    version.add_css_class("about-version-chip");
    version.set_halign(gtk::Align::Center);
    version.set_margin_top(8);
    page.append(&version);
}

/// Release Notes, a sub-page of the window.
fn about_info_rows(page: &gtk::Box, nav: &adw::NavigationView) {
    let info = gtk::ListBox::new();
    info.add_css_class("boxed-list");
    info.set_selection_mode(gtk::SelectionMode::None);
    info.set_margin_top(20);

    let notes_row = adw::ActionRow::builder()
        .title("Release Notes")
        .subtitle(format!("What's new in {}", env!("CARGO_PKG_VERSION")))
        .activatable(true)
        .build();
    notes_row.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
    {
        let nav = nav.clone();
        notes_row.connect_activated(move |_| nav.push_by_tag("notes"));
    }
    info.append(&notes_row);

    page.append(&info);
}

/// The project's links.
fn about_links(page: &gtk::Box) {
    // Each row shows its URL as a hover tooltip.
    page.append(&section_heading("Project"));

    let links = gtk::ListBox::new();
    links.add_css_class("boxed-list");
    links.set_selection_mode(gtk::SelectionMode::None);
    let mk_row = |title: &str, url: &str| -> adw::ActionRow {
        let row = adw::ActionRow::builder()
            .title(title)
            .activatable(true)
            .build();
        row.set_tooltip_text(Some(url));
        row.add_suffix(&gtk::Image::from_icon_name("external-link-symbolic"));
        let url = url.to_string();
        row.connect_activated(move |_| open_uri(&url));
        row
    };
    links.append(&mk_row("Website", "https://luxel.hyprlab.co"));
    links.append(&mk_row(
        "Issues and Feature Requests",
        "https://github.com/hyprlab/luxel/issues",
    ));
    links.append(&mk_row("hyprlab@proton.me", "mailto:hyprlab@proton.me"));
    links.append(&mk_row("Source Code", "https://github.com/hyprlab/luxel"));
    links.append(&mk_row(
        "License (GNU AGPL v3)",
        "https://www.gnu.org/licenses/agpl-3.0.html",
    ));

    // A coffee-cup glyph as the leading icon.
    let coffee = adw::ActionRow::builder()
        .title("Buy Me a Coffee")
        .activatable(true)
        .build();
    coffee.set_tooltip_text(Some("https://buymeacoffee.com/hyprlab"));
    let cup = gtk::Label::new(Some("☕"));
    cup.add_css_class("about-coffee");
    coffee.add_prefix(&cup);
    coffee.add_suffix(&gtk::Image::from_icon_name("external-link-symbolic"));
    coffee.connect_activated(move |_| open_uri("https://buymeacoffee.com/hyprlab"));
    links.append(&coffee);
    page.append(&links);
}

/// The copyright line at the foot of the main page.
fn about_footer(page: &gtk::Box) {
    let footer = gtk::Label::new(Some("© 2026 Hyprlab"));
    footer.add_css_class("dim-label");
    footer.add_css_class("caption");
    footer.set_wrap(true);
    footer.set_justify(gtk::Justification::Center);
    footer.set_margin_top(20);
    page.append(&footer);
}

/// A scrollable About window: the app's identity up top, Release Notes, the
/// project links and the copyright line.
pub(super) fn show(parent: &adw::ApplicationWindow) {
    let win = adw::Window::builder()
        .transient_for(parent)
        .modal(false)
        .title("About Luxel")
        .build();

    // A navigation stack so Release Notes slides in (and back out) within the
    // same window instead of opening another one.
    let nav = adw::NavigationView::new();

    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .build();
    let clamp = adw::Clamp::builder().maximum_size(420).build();
    let page = gtk::Box::new(gtk::Orientation::Vertical, 0);
    page.set_margin_top(18);
    page.set_margin_bottom(12);

    about_identity(&page);
    about_info_rows(&page, &nav);
    about_links(&page);
    about_footer(&page);

    clamp.set_child(Some(&page));
    scroller.set_child(Some(&clamp));

    // The root page holds the identity and links; the sub-page slides over it.
    let main_tv = adw::ToolbarView::new();
    let main_header = adw::HeaderBar::new();
    main_header.add_css_class("flat");
    main_header.set_show_title(false);
    main_tv.add_top_bar(&main_header);
    main_tv.set_content(Some(&scroller));
    nav.add(
        &adw::NavigationPage::builder()
            .title("About Luxel")
            .tag("main")
            .child(&main_tv)
            .build(),
    );
    nav.add(&release_notes_page());

    win.set_content(Some(&nav));
    win.set_default_size(ABOUT_WIDTH, about_height(parent, &main_header, &clamp));
    win.present();
}

/// The About window's height: tall enough for the whole page without a
/// scroll bar, but never past the screen, where the page scrolls after all.
fn about_height(parent: &adw::ApplicationWindow, header: &adw::HeaderBar, page: &adw::Clamp) -> i32 {
    let header = header.measure(gtk::Orientation::Vertical, ABOUT_WIDTH).1;
    let page = page.measure(gtk::Orientation::Vertical, ABOUT_WIDTH).1;
    let screen = parent
        .surface()
        .and_then(|surface| surface.display().monitor_at_surface(&surface))
        .map_or(i32::MAX, |monitor| monitor.geometry().height() - 48);
    (header + page).min(screen)
}
