//! 構文解析・実行時のエラーを定義

#[allow(dead_code)]
#[derive(Debug,Clone,Copy)]
pub enum NodeErrorKind {
    ParserError,
    RuntimeError,
}
#[allow(dead_code)]
#[derive(Debug,Clone,Copy)]
pub enum NodeErrorLevel {
    Hint, Warning, Error
}

#[derive(Debug,Clone)]
pub struct NodeError {
    pub kind: NodeErrorKind,
    pub level: NodeErrorLevel,
    pub message: String,
    pub lineno: i32,
    pub colno: i32,
    pub filename: String,
}

impl std::fmt::Display for NodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let kind_str = match self.kind {
            NodeErrorKind::ParserError => "構文解析",
            NodeErrorKind::RuntimeError => "実行時"
        };
        let level_str = match self.level {
            NodeErrorLevel::Error => "エラー",
            NodeErrorLevel::Warning => "の警告",
            NodeErrorLevel::Hint => "ヒント",
        };
        write!(f, "[{}{}]({}:{}:{}) {}", kind_str, level_str, self.filename, self.lineno, self.colno, self.message)
    }
}
impl NodeError {
    pub fn new(kind: NodeErrorKind, level: NodeErrorLevel, message: String, lineno: i32, colno: i32, filename: String) -> NodeError {
        Self {
            kind,
            level,
            message,
            lineno,
            colno,
            filename,
        }
    }
}
