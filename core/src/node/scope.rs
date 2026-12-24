//! 変数のスコープを定義
use std::collections::HashMap;

use super::{NodeValue, SysArg};

#[derive(Debug,Clone)]
pub struct NodeVarInfo {
    pub level: usize,
    pub no: usize,
    pub name: String,
}

#[derive(Debug,Clone,PartialEq)]
pub struct NodeVarMeta {
    pub read_only: bool,
    pub kind: NodeVarKind,
}
impl Default for NodeVarMeta {
    fn default() -> Self {
        Self::new()
    }
}

impl NodeVarMeta {
    pub fn new() -> Self {
        Self {
            read_only: false,
            kind: NodeVarKind::Empty,
        }
    }
}

#[derive(Debug,Clone)]
pub struct NodeScopeList {
    pub scopes: Vec<NodeScope>,
}
impl Default for NodeScopeList {
    fn default() -> Self {
        Self::new()
    }
}

impl NodeScopeList {
    pub fn new() -> Self {
        // generate system and global
        let sys_scope = NodeScope::new();
        let user_global = NodeScope::new();
        // 0: SYSTEM / 1: USER_GLOBAL / 2: LOCAL ...
        let scopes = vec![sys_scope, user_global];
        Self { scopes }
    }
    #[allow(clippy::len_without_is_empty)] // 必ずシステムとグローバルのスコープがある
    pub fn len(&self) -> usize {
        self.scopes.len()
    }
    pub fn push_local(&mut self, scope: NodeScope) -> usize {
        self.scopes.push(scope);
        self.scopes.len()
    }
    pub fn pop_local(&mut self) -> Option<NodeScope> {
        if self.scopes.len() >= 3 {
            return self.scopes.pop();
        }
        None
    }
    pub fn find_var(&self, name: &str) -> Option<NodeVarInfo> {
        let mut i: isize = (self.scopes.len() - 1) as isize;
        while i >= 0 {
            let scope = &self.scopes[i as usize];
            if let Some(no) = scope.find_var(name) {
                return Some(NodeVarInfo {
                    level: i as usize,
                    no: *no,
                    name: String::from(name),
                })
            }
            i -= 1;
        }
        None
    }
    pub fn set_value(&mut self, level: usize, name: &str, value: NodeValue) -> usize {
        // local or global
        let level = if level >= 2 {
            while self.scopes.len() <= 2 {
                self.scopes.push(NodeScope::new());
            }
            self.scopes.len() - 1
        } else { level };
        let scope = &mut self.scopes[level];
        scope.set_var(name, value)
    }
    pub fn set_value_local_scope(&mut self, name: &str, value: NodeValue) -> NodeVarInfo {
        let local = self.scopes.len() - 1;
        let no = self.set_value(local, name, value);
        NodeVarInfo {
            name: String::from(name),
            level: local,
            no
        }
    }
    pub fn get_var_value(&self, info: &NodeVarInfo) -> Option<NodeValue> {
        let scope: &NodeScope = &self.scopes[info.level];
        if scope.var_values.len() > info.no {
            return Some(scope.var_values[info.no].clone());
        }
        None
    }
    pub fn get_var_value_mut(&mut self, info: &NodeVarInfo) -> Option<&mut NodeValue> {
        if info.level >= 2 {
            // ローカル変数は、現在の関数のスコープから名前で引く
            let local = self.scopes.last_mut()?;
            let no = *local.find_var(&info.name)?;
            return local.var_values.get_mut(no);
        }
        self.scopes[info.level].var_values.get_mut(info.no)
    }
    pub fn get_var_meta(&self, info: &NodeVarInfo) -> Option<NodeVarMeta> {
        let scope: &NodeScope = &self.scopes[info.level];
        if scope.var_values.len() > info.no {
            return Some(scope.var_metas[info.no].clone());
        }
        None
    }
}


#[derive(Debug,Clone)]
pub struct NodeScope {
    pub var_names: HashMap<String, usize>,
    pub var_values: Vec<NodeValue>,
    pub var_metas: Vec<NodeVarMeta>,
}
impl Default for NodeScope {
    fn default() -> Self {
        Self::new()
    }
}

impl NodeScope {
    pub fn new() -> Self {
        // prepare
        let var_names = HashMap::new();
        let var_values = vec![];
        let var_metas = vec![];
        let mut obj = Self {
            var_names,
            var_values,
            var_metas,
        };
        // add sore
        obj.set_var("それ", NodeValue::Empty);
        obj
    }

    pub fn get_var(&self, name: &str) -> NodeValue {
        let no = match self.find_var(name) {
            Some(no) => *no,
            None => return NodeValue::Empty,
        };
        self.var_values[no].clone()
    }

    pub fn find_var(&self, name: &str) -> Option<&usize> {
        self.var_names.get(name)
    }

    pub fn set_var(&mut self, name: &str, new_value: NodeValue) -> usize {
        match self.var_names.get(name) {
            None => {
                let no = self.var_values.len();
                self.var_values.push(new_value);
                self.var_metas.push(NodeVarMeta::new());
                self.var_names.insert(String::from(name), no);
                no
            },
            Some(no) => {
                self.var_values[*no] = new_value;
                *no
            }
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq)]
pub enum NodeVarKind {
    Empty,
    Bool,
    Number,
    String,
    SysFunc(Vec<SysArg>),
    UserFunc(Vec<SysArg>),
    Array,
    Dict,
}
