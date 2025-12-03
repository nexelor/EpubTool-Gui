mod models;
mod epub;

use iced::widget::{button, column, container, text, scrollable, row, text_input, pick_list};
use iced::{Element, Task, Length};
use rfd::FileDialog;

use crate::models::{App, Message, EditorView};
use crate::epub::EpubFile;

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
            Message::OpenFile => {
                return Task::perform(
                    async {
                        FileDialog::new()
                            .add_filter("EPUB", &["epub"])
                            .pick_file()
                    },
                    |file| {
                        if let Some(path) = file {
                            Message::FileSelected(path)
                        } else {
                            Message::NoOp
                        }
                    },
                );
            }
            Message::FileSelected(path) => {
                self.status_message = format!("Loading: {}", path.display());
                let path_clone = path.clone();
                return Task::perform(
                    async move {
                        EpubFile::load(&path_clone)
                    },
                    Message::FileLoaded,
                );
            }
            Message::FileLoaded(result) => {
                match result {
                    Ok(epub) => {
                        self.status_message = format!("Loaded: {} files", epub.files.len());
                        self.epub = Some(epub);
                        self.current_view = EditorView::Overview;
                    }
                    Err(e) => {
                        self.status_message = format!("Error: {}", e);
                    }
                }
            }
            Message::ValidateEpub => {
                if let Some(epub) = &self.epub {
                    let validation = epub.validate();
                    self.validation_results = Some(validation);
                    self.current_view = EditorView::Validation;
                }
            }
            Message::SelectFile(index) => {
                self.selected_file_index = Some(index);
                if let Some(epub) = &self.epub {
                    if let Some(file) = epub.files.get(index) {
                        self.file_content = String::from_utf8_lossy(&file.content).to_string();
                        self.current_view = EditorView::FileEditor;
                    }
                }
            }
            Message::UpdateFileContent(content) => {
                self.file_content = content;
            }
            Message::SaveFileChanges => {
                if let (Some(epub), Some(index)) = (&mut self.epub, self.selected_file_index) {
                    if let Some(file) = epub.files.get_mut(index) {
                        file.content = self.file_content.clone().into_bytes();
                        self.status_message = format!("Saved changes to {}", file.path);
                    }
                }
            }
            Message::ChangeView(view) => {
                self.current_view = view;
            }
            Message::UpdateMetadataTitle(value) => {
                self.metadata_title = value;
            }
            Message::UpdateMetadataAuthor(value) => {
                self.metadata_author = value;
            }
            Message::UpdateMetadataLanguage(value) => {
                self.metadata_language = value;
            }
            Message::ApplyMetadata => {
                if let Some(epub) = &mut self.epub {
                    epub.update_metadata(&self.metadata_title, &self.metadata_author, &self.metadata_language);
                    self.status_message = "Metadata updated successfully".to_string();
                }
            }
            Message::SaveEpub => {
                return Task::perform(
                    async {
                        FileDialog::new()
                            .add_filter("EPUB", &["epub"])
                            .set_file_name("edited.epub")
                            .save_file()
                    },
                    |file| {
                        if let Some(path) = file {
                            Message::SavePath(path)
                        } else {
                            Message::NoOp
                        }
                    },
                );
            }
            Message::SavePath(path) => {
                if let Some(epub) = &self.epub {
                    match epub.save(&path) {
                        Ok(_) => {
                            self.status_message = format!("Saved to: {}", path.display());
                        }
                        Err(e) => {
                            self.status_message = format!("Save error: {}", e);
                        }
                    }
                }
            }
            Message::MoveFileUp(index) => {
                if let Some(epub) = &mut self.epub {
                    if index > 0 {
                        epub.files.swap(index - 1, index);
                        self.status_message = "File moved up".to_string();
                    }
                }
            }
            Message::MoveFileDown(index) => {
                if let Some(epub) = &mut self.epub {
                    if index < epub.files.len() - 1 {
                        epub.files.swap(index, index + 1);
                        self.status_message = "File moved down".to_string();
                    }
                }
            }
            Message::NoOp => {}
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let sidebar = column![
            button("Open EPUB").on_press(Message::OpenFile),
            button("Overview").on_press(Message::ChangeView(EditorView::Overview)),
            button("Validate").on_press(Message::ChangeView(EditorView::Validation)),
            button("Edit Metadata").on_press(Message::ChangeView(EditorView::Metadata)),
            button("File List").on_press(Message::ChangeView(EditorView::FileList)),
            button("Save EPUB").on_press(Message::SaveEpub),
        ]
        .spacing(10)
        .padding(20);

        let main_content = match self.current_view {
            EditorView::Overview => self.view_overview(),
            EditorView::Validation => self.view_validation(),
            EditorView::FileList => self.view_file_list(),
            EditorView::FileEditor => self.view_file_editor(),
            EditorView::Metadata => self.view_metadata(),
        };

        let status_bar = container(
            text(&self.status_message).size(14)
        )
        .padding(10)
        .width(Length::Fill)
        .style(container::rounded_box);

        let content = column![
            row![
                container(sidebar).width(200),
                container(main_content).width(Length::Fill).padding(20),
            ]
            .spacing(20),
            status_bar,
        ]
        .spacing(10)
        .padding(10);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl App {
    fn view_overview(&self) -> Element<'_, Message> {
        if let Some(epub) = &self.epub {
            let overview = column![
                text("EPUB Overview").size(30),
                text(format!("Total files: {}", epub.files.len())),
                text(format!("HTML files: {}", epub.files.iter().filter(|f| f.path.ends_with(".html") || f.path.ends_with(".xhtml")).count())),
                text(format!("Image files: {}", epub.files.iter().filter(|f| f.path.ends_with(".jpg") || f.path.ends_with(".png") || f.path.ends_with(".gif")).count())),
                text(format!("CSS files: {}", epub.files.iter().filter(|f| f.path.ends_with(".css")).count())),
                button("Run Validation").on_press(Message::ValidateEpub),
            ]
            .spacing(15);

            scrollable(overview).into()
        } else {
            text("No EPUB file loaded. Click 'Open EPUB' to begin.").size(20).into()
        }
    }

    fn view_validation(&self) -> Element<'_, Message> {
        if let Some(results) = &self.validation_results {
            let mut items = column![text("Validation Results").size(30)].spacing(10);

            if results.is_empty() {
                items = items.push(text("✓ All checks passed!").size(20));
            } else {
                for result in results {
                    items = items.push(text(format!("⚠ {}", result)));
                }
            }

            scrollable(items).into()
        } else {
            column![
                text("Validation Results").size(30),
                text("Click 'Run Validation' to validate the EPUB file."),
                button("Run Validation").on_press(Message::ValidateEpub),
            ]
            .spacing(15)
            .into()
        }
    }

    fn view_file_list(&self) -> Element<'_, Message> {
        if let Some(epub) = &self.epub {
            let mut list = column![text("File List").size(30)].spacing(10);

            for (index, file) in epub.files.iter().enumerate() {
                let file_row = row![
                    button("↑").on_press(Message::MoveFileUp(index)),
                    button("↓").on_press(Message::MoveFileDown(index)),
                    button(&*file.path).on_press(Message::SelectFile(index)),
                    text(format!("{} bytes", file.content.len())),
                ]
                .spacing(10);

                list = list.push(file_row);
            }

            scrollable(list).into()
        } else {
            text("No EPUB file loaded").into()
        }
    }

    fn view_file_editor(&self) -> Element<'_, Message> {
        if let Some(index) = self.selected_file_index {
            if let Some(epub) = &self.epub {
                if let Some(file) = epub.files.get(index) {
                    let editor = column![
                        text(format!("Editing: {}", file.path)).size(24),
                        text_input("File content...", &self.file_content)
                            .on_input(Message::UpdateFileContent)
                            .padding(10),
                        row![
                            button("Save Changes").on_press(Message::SaveFileChanges),
                            button("Back to List").on_press(Message::ChangeView(EditorView::FileList)),
                        ]
                        .spacing(10),
                    ]
                    .spacing(15);

                    return scrollable(editor).into();
                }
            }
        }

        text("Select a file to edit").into()
    }

    fn view_metadata(&self) -> Element<'_, Message> {
        let editor = column![
            text("Edit Metadata").size(30),
            text("Title:"),
            text_input("Title", &self.metadata_title)
                .on_input(Message::UpdateMetadataTitle)
                .padding(10),
            text("Author:"),
            text_input("Author", &self.metadata_author)
                .on_input(Message::UpdateMetadataAuthor)
                .padding(10),
            text("Language:"),
            text_input("Language (e.g., en)", &self.metadata_language)
                .on_input(Message::UpdateMetadataLanguage)
                .padding(10),
            button("Apply Metadata Changes").on_press(Message::ApplyMetadata),
        ]
        .spacing(15);

        scrollable(editor).into()
    }
}