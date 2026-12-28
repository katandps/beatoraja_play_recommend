use crate::*;

///
/// 難易度表上の楽曲データ
/// 楽曲データベース上に存在するとは限らない
///
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chart {
    title: String,
    artist: Option<String>,
    md5: HashMd5,
    level: String,
    url: Option<String>,
    url_diff: Option<String>,
    comment: Option<String>,
}

impl Chart {
    pub fn new(
        title: String,
        artist: Option<String>,
        md5: HashMd5,
        level: String,
        url: Option<String>,
        url_diff: Option<String>,
        comment: Option<String>,
    ) -> Self {
        Self {
            title,
            artist,
            md5,
            level,
            url,
            url_diff,
            comment,
        }
    }

    pub fn title(&self) -> Title {
        Title::new(self.title.clone())
    }

    pub fn title_text(&self) -> &str {
        &self.title
    }
    pub fn artist(&self) -> Artist {
        Artist::new(self.artist.clone().unwrap_or_default())
    }
    pub fn level(&self) -> Level {
        Level::make(self.level.clone())
    }
    pub fn md5(&self) -> &HashMd5 {
        &self.md5
    }

    pub fn url(&self) -> Option<&str> {
        self.url.as_deref()
    }

    pub fn url_diff(&self) -> Option<&str> {
        self.url_diff.as_deref()
    }

    pub fn comment(&self) -> Option<&str> {
        self.comment.as_deref()
    }

    pub fn artist_option(&self) -> Option<&str> {
        self.artist.as_deref()
    }

    pub fn level_label(&self) -> &str {
        &self.level
    }
}
