use iced::{Element, window, Task};
use iced::widget::text;

pub fn run() -> iced::Result {
    iced::application(init, update, view)
        .window(test_window())
        .run()
}

fn init() -> ((), Task<()>) {
    ((), Task::none())
}

fn update(_state: &mut (), _message: ()) -> Task<()> {
    Task::none()
}

fn view(_state: &()) -> Element<'_, ()> {
    
    text("Hello, world!").into()
}

pub fn test_window() -> window::Settings {
    window::Settings {
        size: (800, 600).into(),
        resizable: true,
        decorations: true,
        ..window::Settings::default()
    }
}