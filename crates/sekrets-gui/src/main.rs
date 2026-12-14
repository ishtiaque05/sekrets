mod icons;
mod screen;
mod style;
mod views;

use iced::{window, Size};
use screen::SekretsApp;

fn window_settings() -> window::Settings {
    #[allow(unused_mut)]
    let mut settings = window::Settings {
        size: Size::new(1040.0, 720.0),
        min_size: Some(Size::new(760.0, 540.0)),
        position: window::Position::Centered,
        icon: icons::window_icon(),
        ..window::Settings::default()
    };
    #[cfg(target_os = "linux")]
    {
        settings.platform_specific.application_id = "sekrets-gui".to_string();
    }
    settings
}

fn main() -> iced::Result {
    iced::application(SekretsApp::title, SekretsApp::update, SekretsApp::view)
        .subscription(SekretsApp::subscription)
        .theme(SekretsApp::theme)
        .window(window_settings())
        .run_with(SekretsApp::new)
}
