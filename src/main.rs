mod models;

use iced::{Element, Task, Length};

use crate::models::{App, Message};

fn main() -> iced::Result {
    iced::application("EPUB Editor", App::update, App::view)
        .window_size((1200.0, 800.0))
        .run_with(App::new)
}

impl App {
    fn new() -> (Self, Task<Message>) {
        (Self::default(), Task::none())
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        
    }
}
