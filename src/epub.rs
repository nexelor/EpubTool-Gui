use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use zip::ZipArchive;
use zip::write::{ZipWriter, FileOptions};
use quick_xml::Reader;
use quick_xml::events::Event;

#[derive(Debug, Clone)]
pub struct EpubFile {
    pub files: Vec<FileEntry>,
}

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub path: String,
    pub content: Vec<u8>,
}

impl EpubFile {
    pub fn load(path: &Path) -> Result<Self, String> {
        let file = File::open(path).map_err(|e| format!("Failed to open file: {}", e))?;
        let mut archive = ZipArchive::new(file).map_err(|e| format!("Failed to read ZIP: {}", e))?;
        
        let mut files = Vec::new();
        
        for i in 0..archive.len() {
            let mut file = archive.by_index(i).map_err(|e| format!("Failed to read file at index {}: {}", i, e))?;
            let file_path = file.name().to_string();
            
            let mut content = Vec::new();
            file.read_to_end(&mut content).map_err(|e| format!("Failed to read content: {}", e))?;
            
            files.push(FileEntry {
                path: file_path,
                content,
            });
        }
        
        Ok(EpubFile { files })
    }
    
    pub fn validate(&self) -> Vec<String> {
        let mut issues = Vec::new();
        
        // Check for mimetype file
        if !self.files.iter().any(|f| f.path == "mimetype") {
            issues.push("Missing 'mimetype' file".to_string());
        } else {
            if let Some(mimetype_file) = self.files.iter().find(|f| f.path == "mimetype") {
                let content = String::from_utf8_lossy(&mimetype_file.content);
                if content.trim() != "application/epub+zip" {
                    issues.push(format!("Invalid mimetype: {}", content));
                }
            }
        }
        
        // Check for META-INF/container.xml
        if !self.files.iter().any(|f| f.path == "META-INF/container.xml") {
            issues.push("Missing 'META-INF/container.xml' file".to_string());
        }
        
        // Check for OPF file
        let has_opf = self.files.iter().any(|f| f.path.ends_with(".opf"));
        if !has_opf {
            issues.push("No OPF (package document) file found".to_string());
        }
        
        // Check for at least one content file
        let has_content = self.files.iter().any(|f| 
            f.path.ends_with(".html") || 
            f.path.ends_with(".xhtml") || 
            f.path.ends_with(".htm")
        );
        if !has_content {
            issues.push("No HTML/XHTML content files found".to_string());
        }
        
        // Validate XML files
        for file in &self.files {
            if file.path.ends_with(".opf") || 
               file.path.ends_with(".ncx") || 
               file.path.ends_with(".xml") ||
               file.path.ends_with(".xhtml") {
                if let Err(e) = self.validate_xml(&file.content) {
                    issues.push(format!("XML validation error in '{}': {}", file.path, e));
                }
            }
        }
        
        issues
    }
    
    fn validate_xml(&self, content: &[u8]) -> Result<(), String> {
        let mut reader = Reader::from_reader(content);
        reader.config_mut().check_end_names = false;
        
        let mut buf = Vec::new();
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Eof) => break,
                Err(e) => return Err(format!("XML parsing error: {}", e)),
                _ => {},
            }
            buf.clear();
        }
        
        Ok(())
    }
    
    pub fn update_metadata(&mut self, title: &str, author: &str, language: &str) {
        // Find and update the OPF file
        for file in &mut self.files {
            if file.path.ends_with(".opf") {
                let content = String::from_utf8_lossy(&file.content).to_string();
                
                // Simple string replacement approach for metadata
                let updated = Self::update_opf_metadata(&content, title, author, language);
                file.content = updated.into_bytes();
                break;
            }
        }
    }
    
    fn update_opf_metadata(opf_content: &str, title: &str, author: &str, language: &str) -> String {
        let mut result = opf_content.to_string();
        
        // Update title
        if !title.is_empty() {
            if let Some(start) = result.find("<dc:title>") {
                if let Some(end) = result[start..].find("</dc:title>") {
                    let end_pos = start + end;
                    result.replace_range(start..end_pos + 11, &format!("<dc:title>{}</dc:title>", title));
                }
            }
        }
        
        // Update author/creator
        if !author.is_empty() {
            if let Some(start) = result.find("<dc:creator") {
                if let Some(tag_end) = result[start..].find(">") {
                    let content_start = start + tag_end + 1;
                    if let Some(end) = result[content_start..].find("</dc:creator>") {
                        let end_pos = content_start + end;
                        result.replace_range(content_start..end_pos, author);
                    }
                }
            }
        }
        
        // Update language
        if !language.is_empty() {
            if let Some(start) = result.find("<dc:language>") {
                if let Some(end) = result[start..].find("</dc:language>") {
                    let end_pos = start + end;
                    result.replace_range(start..end_pos + 14, &format!("<dc:language>{}</dc:language>", language));
                }
            }
        }
        
        result
    }
    
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let file = File::create(path).map_err(|e| format!("Failed to create file: {}", e))?;
        let mut zip = ZipWriter::new(file);
        
        let options = FileOptions::<()>::default()
            .compression_method(zip::CompressionMethod::Deflated);
        
        // Write mimetype first (uncompressed as per EPUB spec)
        if let Some(mimetype) = self.files.iter().find(|f| f.path == "mimetype") {
            let mimetype_options = FileOptions::<()>::default()
                .compression_method(zip::CompressionMethod::Stored);
            zip.start_file("mimetype", mimetype_options)
                .map_err(|e| format!("Failed to start mimetype: {}", e))?;
            zip.write_all(&mimetype.content)
                .map_err(|e| format!("Failed to write mimetype: {}", e))?;
        }
        
        // Write all other files
        for file in &self.files {
            if file.path == "mimetype" {
                continue; // Already written
            }
            
            zip.start_file(&file.path, options)
                .map_err(|e| format!("Failed to start file '{}': {}", file.path, e))?;
            zip.write_all(&file.content)
                .map_err(|e| format!("Failed to write file '{}': {}", file.path, e))?;
        }
        
        zip.finish().map_err(|e| format!("Failed to finish ZIP: {}", e))?;
        Ok(())
    }
}