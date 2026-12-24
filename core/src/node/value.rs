//! ノードの値と、値同士の演算を定義
use std::cell::{RefCell, RefMut};
use std::rc::Rc;

use super::{nodes_to_string, Node, NodeVarInfo};

// I to B => (i != FALSE_VALUE)
const FALSE_VALUE:isize = 0;
const TRUE_VALUE:isize = 1;

/// ノードの値を定義したもの
#[derive(Debug,Clone)]
pub enum NodeValue {
    Empty,
    S(String),
    I(isize),
    F(f64),
    B(bool),
    A(Vec<NodeValue>),
    Link(Rc<RefCell<NodeValue>>),
    NodeList(Vec<Node>),
    LetVar(NodeValueParamLet),
    GetVar(NodeVarInfo),
    Operator(NodeValueParamOperator),
    CallFunc(String, usize, Vec<Node>), // 関数(FuncNo, Args) CallFuncNo link to context.CallFuncs[FuncNo]
}
impl NodeValue {
    pub fn from_str(v: &str) -> Self {
        Self::S(v.to_string())
    }
    pub fn to_string(&self) -> String {
        match self {
            NodeValue::Empty => String::from(""),
            NodeValue::S(v) => format!("{}", v),
            NodeValue::I(v) => format!("{}", v),
            NodeValue::F(v) => format!("{}", v),
            NodeValue::B(v) => if *v { String::from("真") } else { String::from("偽") },
            NodeValue::A(v) => format!("A[len({})]", v.len()),
            NodeValue::Link(v) => {
                let b: RefMut<NodeValue> = v.borrow_mut();
                format!("Link:{}", b.to_string())
            },
            NodeValue::LetVar(v) => format!("{}={}", v.var_info.name, nodes_to_string(&v.value_node, ",")),
            NodeValue::NodeList(nodes) => format!("[{}]", nodes_to_string(&nodes, ",")),
            NodeValue::Operator(op) => format!("({})[{}]", op.flag, nodes_to_string(&op.nodes, ",")),
            NodeValue::GetVar(v) => format!("{}", v.name.clone()),
            NodeValue::CallFunc(name, _no, nodes) => format!("{}({})", name, nodes_to_string(&nodes, ",")),
            // _ => String::from(""),
        }
    }
    pub fn to_bool(&self) -> bool {
        match self {
            NodeValue::B(v) => *v,
            _ => {
                let v = self.to_int(0);
                v != FALSE_VALUE
            }
        }
    }
    pub fn to_int(&self, def_value: isize) -> isize {
        match self {
            NodeValue::Empty => def_value,
            NodeValue::S(v) => v.parse().unwrap_or(def_value),
            NodeValue::I(v) => *v,
            NodeValue::F(v) => *v as isize,
            NodeValue::CallFunc(_, v, _) => *v as isize,
            NodeValue::B(v) => if *v { TRUE_VALUE } else { FALSE_VALUE },
            _ => def_value,
        }
    }
    pub fn to_float(&self, def_value: f64) -> f64 {
        match self {
            NodeValue::Empty => def_value,
            NodeValue::S(v) => v.parse().unwrap_or(def_value),
            NodeValue::I(v) => *v as f64,
            NodeValue::F(v) => *v as f64,
            NodeValue::B(v) => if *v { TRUE_VALUE as f64 } else { FALSE_VALUE as f64 }
            _ => def_value,
        }
    }
    /// ノード一覧を複製せずに参照する(ノード一覧でなければ空)
    pub fn as_nodes(&self) -> &[Node] {
        match self {
            NodeValue::NodeList(nodes) => nodes,
            _ => &[],
        }
    }
    pub fn to_nodes(&self) -> Vec<Node> {
        match self {
            NodeValue::NodeList(nodes) => return nodes.clone(),
            _ => vec![],
        }
    }
    pub fn get_array_index(&self, index: usize) -> Option<NodeValue> {
        return match self {
            NodeValue::A(nlist) => {
                let v = nlist[index].clone();
                return Some(v);
            }
            _ => None
        }
    }
    pub fn get_array_index_mut(&mut self, index: usize) -> Option<&mut NodeValue> {
        return match self {
            NodeValue::A(nlist) => {
                return nlist.get_mut(index);
            }
            _ => None
        }
    }
    pub fn set_array_index(&mut self, index: usize, value: NodeValue) -> bool {
        match self {
            NodeValue::A(nlist) => {
                while nlist.len() <= index {
                    nlist.push(NodeValue::Empty);
                }
                nlist[index] = value;
                return true;
            }
            _ => {},
        }
        return false;
    }
}

/// NodeValue 同士の計算を行うメソッドを定義
impl NodeValue {
    pub fn calc_plus(left: &NodeValue, right: &NodeValue) -> NodeValue {
        match (left, right) {
            // number
            (NodeValue::I(lv), NodeValue::I(rv)) => NodeValue::I(lv + rv),
            (NodeValue::F(lv), NodeValue::I(rv)) => NodeValue::F(lv + *rv as f64),
            (NodeValue::I(lv), NodeValue::F(rv)) => NodeValue::F(*lv as f64 + rv),
            (NodeValue::F(lv), NodeValue::F(rv)) => NodeValue::F(lv + rv),
            // string
            (NodeValue::S(lv), NodeValue::S(rv)) => NodeValue::S(format!("{}{}", lv, rv)),
            // string + number
            (NodeValue::S(lv), NodeValue::I(rv)) => NodeValue::I(lv.parse().unwrap_or(0) as isize + rv),
            (NodeValue::S(lv), NodeValue::F(rv)) => NodeValue::F(lv.parse().unwrap_or(0.0) as f64 + rv),
            // other
            _ => NodeValue::Empty,
        }
    }
    pub fn calc_plus_str(left: &NodeValue, right: &NodeValue) -> NodeValue {
        let s = format!("{}{}", left.to_string(), right.to_string());
        NodeValue::S(s)
    }
    pub fn calc_minus(left: &NodeValue, right: &NodeValue) -> NodeValue {
        match right {
            NodeValue::I(rv) => NodeValue::I(left.to_int(0) - rv),
            NodeValue::F(rv) => NodeValue::F(left.to_float(0.0) - rv),
            _ => NodeValue::Empty,
        }
    }
    pub fn calc_mul(left: &NodeValue, right: &NodeValue) -> NodeValue {
        match (left, right) {
            (NodeValue::I(lv), NodeValue::I(rv)) => NodeValue::I(lv * rv),
            (NodeValue::I(lv), _) => NodeValue::F((*lv as f64) * right.to_float(0.0)),
            (NodeValue::F(lv), _) => NodeValue::F(*lv * right.to_float(0.0)),
            (NodeValue::S(lv), NodeValue::I(times)) => NodeValue::S(Self::repeat_str(lv, *times as usize)),
            (_, _) => NodeValue::Empty,
        }
    }
    fn repeat_str(s: &str, times: usize) -> String {
        let mut res = String::new();
        for _ in 0..times {
            res.push_str(s);
        }
        res
    }
    pub fn calc_div(left: &NodeValue, right: &NodeValue) -> NodeValue {
        match (left, right) {
            (NodeValue::I(lv), NodeValue::I(rv)) => NodeValue::F(*lv as f64 / *rv as f64),
            (NodeValue::I(lv), NodeValue::F(rv)) => NodeValue::F((*lv as f64) / *rv as f64),
            (NodeValue::F(lv), NodeValue::I(rv)) => NodeValue::F((*lv as f64) / *rv as f64),
            (NodeValue::F(lv), NodeValue::F(rv)) => NodeValue::F((*lv as f64) / *rv as f64),
            (NodeValue::S(_), _) => NodeValue::F(left.to_float(0.0) / right.to_float(0.0)),
            (_, _) => NodeValue::Empty,
        }
    }
    pub fn calc_mod(left: &NodeValue, right: &NodeValue) -> NodeValue {
        match (left, right) {
            (NodeValue::I(lv), NodeValue::I(rv)) => NodeValue::I(*lv % *rv),
            (NodeValue::I(lv), NodeValue::F(rv)) => NodeValue::F((*lv as f64) % *rv as f64),
            (NodeValue::F(lv), NodeValue::I(rv)) => NodeValue::F((*lv as f64) % *rv as f64),
            (NodeValue::F(lv), NodeValue::F(rv)) => NodeValue::F((*lv as f64) % *rv as f64),
            (NodeValue::S(_), _) => NodeValue::F(left.to_float(0.0) / right.to_float(0.0)),
            (_, _) => NodeValue::Empty,
        }
    }
    pub fn calc_eq(left: &NodeValue, right: &NodeValue) -> NodeValue {
        NodeValue::B(left.to_int(0) == right.to_int(0))
    }
    pub fn calc_noteq(left: &NodeValue, right: &NodeValue) -> NodeValue {
        NodeValue::B(left.to_int(0) != right.to_int(0))
    }
    pub fn calc_gt(left: &NodeValue, right: &NodeValue) -> NodeValue {
        NodeValue::B(left.to_float(0.0) > right.to_float(0.0))
    }
    pub fn calc_gteq(left: &NodeValue, right: &NodeValue) -> NodeValue {
        NodeValue::B(left.to_float(0.0) >= right.to_float(0.0))
    }
    pub fn calc_lt(left: &NodeValue, right: &NodeValue) -> NodeValue {
        NodeValue::B(left.to_float(0.0) < right.to_float(0.0))
    }
    pub fn calc_lteq(left: &NodeValue, right: &NodeValue) -> NodeValue {
        NodeValue::B(left.to_float(0.0) <= right.to_float(0.0))
    }
    pub fn calc_and(left: &NodeValue, right: &NodeValue) -> NodeValue {
        NodeValue::B(left.to_bool() && right.to_bool())
    }
    pub fn calc_or(left: &NodeValue, right: &NodeValue) -> NodeValue {
        NodeValue::B(left.to_bool() || right.to_bool())
    }
    pub fn calc_pow(left: &NodeValue, right: &NodeValue) -> NodeValue {
        match (left, right) {
            (NodeValue::I(l),NodeValue::I(r)) => NodeValue::I((*l).pow(*r as u32)),
            (NodeValue::F(l),NodeValue::I(r)) => NodeValue::F((*l).powi(*r as i32)),
            (NodeValue::F(l),NodeValue::F(r)) => NodeValue::F((*l).powf(*r)),
            (_, _) => NodeValue::Empty,
        }
    }
}

#[derive(Debug,Clone)]
pub struct NodeValueParamLet {
    pub var_info: NodeVarInfo,
    pub value_node: Vec<Node>,
    pub index_node: Vec<Node>,
}

#[derive(Debug,Clone)]
pub struct NodeValueParamOperator {
    pub flag: char,
    pub nodes: Vec<Node>,
}
