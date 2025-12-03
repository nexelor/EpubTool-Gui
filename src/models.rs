use std::path::PathBuf;
use crate::epub::EpubFile;

#[derive(Default)]
pub struct App {
    pub epub: Option<EpubFile>,
    pub current_view: EditorView,
    pub status_message: String,
    pub validation_results: Option<Vec<String>>,
    pub selected_file_index: Option<usize>,
    pub file_content: String,
    pub metadata_title: String,
    pub metadata_author: String,
    pub metadata_language: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub enum EditorView {
    #[default]
    Overview,
    Validation,
    FileList,
    FileEditor,
    Metadata,
}

#[derive(Debug, Clone)]
pub enum Message {
    OpenFile,
    FileSelected(PathBuf),
    FileLoaded(Result<EpubFile, String>),
    ValidateEpub,
    SelectFile(usize),
    UpdateFileContent(String),
    SaveFileChanges,
    ChangeView(EditorView),
    UpdateMetadataTitle(String),
    UpdateMetadataAuthor(String),
    UpdateMetadataLanguage(String),
    ApplyMetadata,
    SaveEpub,
    SavePath(PathBuf),
    MoveFileUp(usize),
    MoveFileDown(usize),
    NoOp,
}