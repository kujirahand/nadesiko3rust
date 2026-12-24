//! 構文解析後のノードを定義

mod context;
mod error;
mod scope;
mod value;

pub use context::*;
pub use error::*;
pub use scope::*;
pub use value::*;

/// ノードの種類
#[allow(dead_code)]
#[derive(Debug,PartialEq,Clone,Copy)]
pub enum NodeKind {
    Nop,
    Comment,
    NodeList,
    Int,
    Bool,
    Number,
    String,
    GetVarGlobal, // グローバル変数の取得
    LetVarGlobal, // グローバル変数への代入
    GetVarLocal,
    LetVarLocal,
    Operator,
    CallSysFunc,
    CallUserFunc,
    If,
    Kai,
    Break,
    Continue,
    Return,
    For,
    ArrayCreate,
    ArrayRef,
    ArrayLet,
}

/// ソースコード情報を表す構造体
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NodePos {
    pub start: i32,
    pub end: i32,
    pub fileno: i32,
    pub col: i32,
    pub row: i32,
}
impl NodePos {
    pub fn empty() -> Self {
        NodePos {
            start: 0,
            end: 0,
            row: 0,
            col: 0,
            fileno: 0,
        }
    }
    pub fn new(start: i32, end: i32, row: i32, col: i32, fileno: i32) -> Self {
        NodePos {
            start,
            end,
            row,
            col,
            fileno,
        }
    }
}

/// ノード構造体
#[derive(Debug, Clone)]
pub struct Node {
    pub kind: NodeKind,
    pub value: NodeValue,
    pub josi: Option<String>,
    pub pos: NodePos,
}
impl std::fmt::Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = match self.kind {
            NodeKind::Nop => String::from("Nop"),
            NodeKind::NodeList => format!("NodeList:{}", self.value),
            NodeKind::Int => format!("{}", self.value.to_int(0)),
            NodeKind::Number => format!("{}", self.value.to_float(0.0)),
            NodeKind::Bool => self.value.to_string(),
            NodeKind::String => format!("\"{}\"", self.value),
            NodeKind::Comment => format!("/* {} */", self.value),
            NodeKind::LetVarGlobal => format!("Let:{}", self.value),
            NodeKind::GetVarGlobal => self.value.to_string(),
            NodeKind::LetVarLocal => format!("LetLocal:{}", self.value),
            NodeKind::GetVarLocal => format!("Local({})", self.value),
            NodeKind::Operator => self.value.to_string(),
            NodeKind::CallSysFunc => format!("Sys:{}", self.value),
            NodeKind::CallUserFunc => format!("Usr:{}", self.value),
            NodeKind::If => format!("If:{}", self.value),
            NodeKind::Kai => format!("N回:{}", self.value),
            NodeKind::Break => String::from("Break"),
            NodeKind::Continue => String::from("Continue"),
            NodeKind::For => String::from("For"),
            NodeKind::Return => format!("戻る:{}", self.value),
            NodeKind::ArrayCreate => "配列生成".to_string(),
            NodeKind::ArrayRef => "配列参照".to_string(),
            NodeKind::ArrayLet => "配列代入".to_string(),
            // _ => format!("{:?}", self.kind),
        };
        f.write_str(&s)
    }
}
impl Node {
    /// 新規ノードを作成
    pub fn new(kind: NodeKind, value: NodeValue, josi: Option<String>, pos: NodePos) -> Self {
        Self {
            kind,
            value,
            josi,
            pos,
        }
    }
    pub fn new_nop() -> Self {
        Node::new(NodeKind::Nop, NodeValue::Empty, None, NodePos::empty())
    }
    pub fn new_operator(operator: char, node_l: Node, node_r: Node, josi: Option<String>, pos: NodePos) -> Self {
        Node::new(
            NodeKind::Operator, 
            NodeValue::Operator(NodeValueParamOperator {
                flag: operator,
                nodes: vec![node_l, node_r],
            }),
            josi, pos,
        )
    }
    pub fn new_node_list(list: Vec<Node>, pos: NodePos) -> Self {
        Node::new(
            NodeKind::NodeList,
            NodeValue::NodeList(list),
            None,
            pos,
        )
    }
    pub fn get_josi_str(&self) -> String {
        match &self.josi {
            Some(josi_str) =>  josi_str.clone(),
            None => String::from(""),
        }
    }
    pub fn eq_josi(&self, dest_josi: &str) -> bool {
        match &self.josi {
            Some(j) => j.eq(dest_josi),
            None => dest_josi.is_empty(),
        }
    }
    pub fn is_renbun_josi(&self) -> bool {
        match &self.josi {
            None => false,
            Some(j) => j.eq("して") || j.eq("って") || j.eq("きて"),
        }
    }
}

pub fn nodes_to_string(nodes: &[Node], delimiter: &str) -> String {
    join_nodes(nodes, delimiter, |node| format!("S{}: ", node.pos.start))
}

pub fn nodes_to_string_lineno(nodes: &[Node], delimiter: &str) -> String {
    join_nodes(nodes, delimiter, |node| format!("L{}: ", node.pos.row))
}

/// ノードを連結する。改行区切りの時だけ各行の先頭に位置情報を付ける
fn join_nodes(nodes: &[Node], delimiter: &str, line_head: impl Fn(&Node) -> String) -> String {
    let lines: Vec<String> = nodes.iter().map(|node| {
        if delimiter == "\n" {
            format!("{}{}", line_head(node), node)
        } else {
            node.to_string()
        }
    }).collect();
    lines.join(delimiter)
}
