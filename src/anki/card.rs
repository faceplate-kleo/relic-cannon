use std::fmt::{Display, Formatter};
use std::path::PathBuf;

pub struct Card {
    front_title: Content,
    front_secondary: Option<Content>,

    back_title: Content,
    back_secondary: Option<Content>,
}

#[derive(Debug, Clone)]
pub enum Content {
    Text(String),
    Image(Image),
}

impl Display for Content {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Text(data) => write!(f, "{}", data),
            Self::Image(data) => write!(f, "{}", data.path.to_str().unwrap()),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Image {
    path: PathBuf,
}

impl Card {
    // TODO should this just be `Display`?
    pub fn render(&self) -> String {
        let field_specifiers = vec![
            "front_title",
            "front_secondary",
            "back_title",
            "back_secondary",
        ];
        let field_header = field_specifiers.join(";");
        let field_data = format!(
            "{};{};{};{};",
            self.front_title,
            self.front_secondary
                .clone()
                .unwrap_or(Content::Text("".to_string())),
            self.back_title,
            self.back_secondary
                .clone()
                .unwrap_or(Content::Text("".to_string())),
        );
        format!("{}\n{}", field_header, field_data)
    }
}
