//! 実行コンテキストと、システム関数の登録を定義
use std::collections::HashMap;

use super::*;

#[derive(Clone)]
pub struct NodeContext {
    pub debug_mode: bool,
    pub callstack_level: usize,
    pub labels: HashMap<String, Node>,
    pub scopes: NodeScopeList,
    pub files: Vec<String>,
    pub sysfuncs: Vec<SysFuncInfo>,
    errors: Vec<NodeError>,
    error_count: usize,
    pub try_break: Option<usize>,
    pub try_continue: Option<usize>,
    pub try_return: Option<usize>,
    pub return_level: usize,
    pub print_log: String,
    /// set print function
    pub print_fn: Option<fn(&str)>,
}

impl Default for NodeContext {
    fn default() -> Self {
        Self::new()
    }
}

impl NodeContext {
    pub fn new() -> Self {
        NodeContext {
            debug_mode: false,
            callstack_level: 0,
            labels: HashMap::new(),
            scopes: NodeScopeList::new(),
            files: vec![],
            sysfuncs: vec![],
            errors: vec![],
            error_count: 0,
            try_break: None,
            try_continue: None,
            try_return: None,
            return_level: 0,
            print_log: String::new(),
            print_fn: None,
        }
    }
    // for file management
    pub fn set_filename(&mut self, filename: &str) -> i32 {
        match self.find_files(filename) {
            Some(fileno) => fileno,
            None => {
                let fileno = self.files.len() as i32;
                self.files.push(filename.to_string());
                fileno
            },
        }
    }
    /// get file name
    pub fn get_filename(&self, fileno: i32) -> String {
        if fileno < 0 || fileno as usize >= self.files.len() {
            return String::from("");
        }
        self.files[fileno as usize].clone()
    }
    pub fn find_files(&self, filename: &str) -> Option<i32> {
        for (i, fname) in self.files.iter().enumerate() {
            if fname == filename { return Some(i as i32); }
        }
        None
    }
    // for error
    pub fn has_error(&self) -> bool {
        self.error_count > 0
    }
    pub fn get_error_str(&self) -> String {
        let mut res = String::new();
        for e in self.errors.iter() {
            res.push_str(&format!("{}\n", e));
        }
        res
    }
    pub fn throw_error(&mut self, kind: NodeErrorKind, level: NodeErrorLevel, msg: String, pos: NodePos) {
        let filename = self.get_filename(pos.fileno);
        let err = NodeError::new(kind, level, msg, pos.row, pos.col, filename);
        // println!("{}", &err.to_string());
        self.errors.push(err);
        if let NodeErrorLevel::Error = level { self.error_count += 1 }
    }
    pub fn throw_runtime_error(&mut self, msg: String, pos: NodePos) {
        self.throw_error(NodeErrorKind::RuntimeError, NodeErrorLevel::Error, msg, pos);
    }
    // for scope variables
    pub fn find_var_info(&self, name: &str) -> Option<NodeVarInfo> {
        self.scopes.find_var(name)
    }
    pub fn get_var_value(&self, info: &NodeVarInfo) -> Option<NodeValue> {
        if info.level >= 2 {
            // local
            let local: &NodeScope = self.scopes.scopes.last().unwrap();
            if local.var_values.len() > info.no {
                Some(local.var_values[info.no].clone())
            } else {
                None
            }
        } else {
            // system or global 
            self.scopes.get_var_value(info)
        }
    }
    #[allow(dead_code)]
    pub fn get_var_meta(&self, info: &NodeVarInfo) -> Option<NodeVarMeta> {
        self.scopes.get_var_meta(info)
    }
    // add system func
    pub fn add_sysfunc(&mut self, name: &str, args: Vec<SysArg>, func: SysFuncType) -> usize {
        // add func to sysfuncs
        let sys_no = self.sysfuncs.len();
        let sfi = SysFuncInfo{ func };
        self.sysfuncs.push(sfi);
        // add name to scope
        let scope = &mut self.scopes.scopes[0];
        let no = scope.set_var(name, NodeValue::CallFunc(String::from(name), sys_no, vec![]));
        scope.var_metas[no].read_only = true;
        scope.var_metas[no].kind = NodeVarKind::SysFunc(args);
        sys_no     
    }
    pub fn add_sysvar(&mut self, name: &str, value: NodeValue) -> usize {
        let no = self.add_sysconst(name, value);
        let scope = &mut self.scopes.scopes[0];
        scope.var_metas[no].read_only = false;
        no
    }
    pub fn add_sysconst(&mut self, name: &str, value: NodeValue) -> usize {
        let kind =  match &value {
            NodeValue::B(_) => { NodeVarKind::Bool },
            NodeValue::S(_) => { NodeVarKind::String },
            NodeValue::I(_) => { NodeVarKind::Number },
            NodeValue::F(_) => { NodeVarKind::Number },
            _ => { NodeVarKind::Empty }
        };
        let scope = &mut self.scopes.scopes[0];
        let no = scope.set_var(name, value);
        scope.var_metas[no].read_only = true;
        scope.var_metas[no].kind = kind;
        no
    }
    /// print
    pub fn print(&mut self, str: &str) {
        // add to log
        self.print_log.push_str(str);
        // call print function
        match &self.print_fn {
            Some(f) => f(str),
            None => {
                print!("{}", str); // default
            }
        };
    }
    /// println
    pub fn println(&mut self, str: &str) {
        let disp = format!("{}\n", str);
        self.print(&disp);
    }

}

type SysFuncType = fn(&mut NodeContext, Vec<NodeValue>) -> Option<NodeValue>;

#[derive(Clone)]
pub struct SysFuncInfo {
    pub func: SysFuncType,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SysArg {
    pub name: String, 
    pub josi_list: Vec<String>
}

pub fn sysargs(args: &[&[&str]]) -> Vec<SysArg> {
    let mut result = vec![];
    let mut a: char = 'A';
    for arg in args.iter() {
        let mut arg_res: Vec<String> = vec![];
        for a in arg.iter() {
            arg_res.push(String::from(*a));
        }
        let a_name = String::from(a);
        result.push(SysArg{ name: a_name, josi_list: arg_res });
        a = ((a as u8) + 1u8) as char;
    }
    result
}
