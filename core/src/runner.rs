//! インタプリタ Node を順に実行する
// 走者 - Vec<Node>を順に実行
use crate::{tokenizer, parser};
use crate::node::*;
use crate::sys_function_debug;
use crate::sys_function;

pub fn run_node(ctx: &mut NodeContext, cur: &Node) -> Option<NodeValue> {
    let mut result = NodeValue::Empty;
    match cur.kind {
        NodeKind::Nop => {},
        NodeKind::Comment => {},
        NodeKind::LetVarGlobal => result = run_let(ctx, cur),
        NodeKind::Int => result = cur.value.clone(),
        NodeKind::Bool => result = cur.value.clone(),
        NodeKind::Number => result = cur.value.clone(),
        NodeKind::String => result = cur.value.clone(),
        NodeKind::GetVarGlobal => result = run_get_var(ctx, cur).unwrap_or(NodeValue::Empty),
        NodeKind::Operator => result = run_operator(ctx, cur),
        NodeKind::CallSysFunc => result = run_call_sysfunc(ctx, cur),
        NodeKind::CallUserFunc => result = run_call_userfunc(ctx, cur),
        NodeKind::NodeList => {
            result = match run_nodes(ctx, cur.value.as_nodes()) {
                Ok(value) => value,
                Err(_) => return None,
            };
        },
        NodeKind::If => if let Some(v) = run_if(ctx, cur) { result = v },
        NodeKind::Kai => if let Some(v) = run_kai(ctx, cur) { result = v },
        NodeKind::For => if let Some(v) = run_for(ctx, cur) { result = v },
        NodeKind::Break => { ctx.try_break = Some(ctx.callstack_level) },
        NodeKind::Continue => { ctx.try_continue = Some(ctx.callstack_level) },
        NodeKind::Return => result = run_return(ctx, cur),
        NodeKind::ArrayCreate => result = run_array_create(ctx, cur),
        NodeKind::ArrayRef => result = run_array_ref(ctx, cur),
        NodeKind::ArrayLet => result = run_array_let(ctx, cur),
        _ => { println!("[エラー] runner未実装のノード :{:?}", cur); return None; }
    }
    Some(result)
}

pub fn run_nodes(ctx: &mut NodeContext, nodes: &[Node]) -> Result<NodeValue, String> {
    ctx.callstack_level += 1;
    let mut result = NodeValue::Empty;
    for cur in nodes {
        if ctx.has_error() { ctx.callstack_level -= 1; return Err(ctx.get_error_str()); }
        // 「抜ける」「続ける」「戻る」の途中なら残りを実行しない
        if ctx.try_continue.is_some() || ctx.try_break.is_some() || ctx.try_return.is_some() {
            ctx.callstack_level -= 1;
            return Ok(NodeValue::Empty);
        }
        if ctx.debug_mode {
            println!("[RUN:{:2}] {}{}", cur.pos.start, indent_str(ctx.callstack_level-1), cur);
        }
        if let Some(v) = run_node(ctx, cur) { result = v; }
    }
    ctx.callstack_level -= 1;
    // 最後の文で起きたエラーも呼び出し元に返す
    if ctx.callstack_level == 0 && ctx.has_error() { return Err(ctx.get_error_str()); }
    Ok(result)
}


pub fn run_return(ctx: &mut NodeContext, cur: &Node) -> NodeValue {
    match &cur.value {
        NodeValue::NodeList(nodes) => {
            let node = &nodes[0];
            let result = run_node(ctx, node).unwrap_or(NodeValue::Empty);
            ctx.scopes.set_value_local_scope("それ", result.clone());
            ctx.try_return = Some(ctx.callstack_level);
            // println!("*** RETUEN *** それ={}", result.clone().to_string());
            // panic!("!enter");
            result
        },
        _ => NodeValue::Empty,
    }
}

/// 繰り返しの本体を実行した後で「抜ける」「続ける」「戻る」を処理する。繰り返しを終えるべきならtrueを返す
fn should_exit_loop(ctx: &mut NodeContext) -> bool {
    // 抜けるの処理
    if ctx.try_break.take().is_some() { return true; }
    // 続けるの処理
    if ctx.try_continue.take().is_some() { return false; }
    // 戻るの処理 (try_returnは関数呼び出し側で解除する)
    ctx.try_return.is_some()
}

pub fn run_for(ctx: &mut NodeContext, cur: &Node) -> Option<NodeValue> {
    let nodes = cur.value.as_nodes();
    let loop_node = &nodes[0];
    let kara_node = &nodes[1];
    let made_node = &nodes[2];
    let body_node = &nodes[3];
    let kara_v = run_node(ctx, kara_node).unwrap_or(NodeValue::Empty);
    let made_v = run_node(ctx, made_node).unwrap_or(NodeValue::Empty);
    let mut result = None;
    for i in kara_v.to_int(0)..=made_v.to_int(0) {
        if loop_node.kind == NodeKind::GetVarGlobal {
            if let NodeValue::GetVar(info) = &loop_node.value {
                let name: String = info.name.clone();
                ctx.scopes.set_value(info.level, &name, NodeValue::I(i));
            }
        }
        result = run_node(ctx, body_node);
        if should_exit_loop(ctx) { break; }
    }
    result
}

pub fn run_kai(ctx: &mut NodeContext, cur: &Node) -> Option<NodeValue> {
    let nodes = cur.value.as_nodes();
    let kaisu_node = &nodes[0];
    let body_node = &nodes[1];
    let kaisu = run_node(ctx, kaisu_node).unwrap_or(NodeValue::I(0));
    let mut result = None;
    for i in 0..kaisu.to_int(0) {
        ctx.scopes.set_value_local_scope("回数", NodeValue::I(i + 1));
        result = run_node(ctx, body_node);
        if should_exit_loop(ctx) { break; }
    }
    result
}

pub fn run_if(ctx: &mut NodeContext, cur: &Node) -> Option<NodeValue> {
    let nodes = cur.value.as_nodes();
    let cond: &Node = &nodes[0];
    let true_node: &Node = &nodes[1];
    let false_node: &Node = &nodes[2];
    match run_node(ctx, cond) {
        None => None,
        Some(cond_v) => {
            if cond_v.to_bool() {
                run_node(ctx, true_node)
            } else {
                run_node(ctx, false_node)
            }
        }
    }
}

fn run_call_sysfunc(ctx: &mut NodeContext, node: &Node) -> NodeValue {
    let mut args: Vec<NodeValue> = vec![];
    let func_no = match &node.value {
        NodeValue::CallFunc(func_name, no, nodes) => {
            for n in nodes.iter() {
                let v = match run_nodes(ctx, std::slice::from_ref(n)) {
                    Ok(v) => v,
                    Err(err) => {
                        ctx.throw_error(
                            NodeErrorKind::RuntimeError, NodeErrorLevel::Error, 
                            format!("『{}』の呼び出しでエラー。{}", func_name, err), 
                            node.pos);
                        return NodeValue::Empty;
                    }
                };
                args.push(v);
            }
            *no
        }
        _ => return NodeValue::Empty,
    };
    let info:&SysFuncInfo = &ctx.sysfuncs[func_no];
    let result = (info.func)(ctx, args);
    match result {
        Some(value) => {
            ctx.scopes.set_value_local_scope("それ", value.clone());
            value
        },
        None => NodeValue::Empty,
    }
}

fn run_call_userfunc(ctx: &mut NodeContext, node: &Node) -> NodeValue {
    // 関数呼び出しの引数を得る
    let (func_name, func_no, arg_nodes) = match &node.value {
        NodeValue::CallFunc(func_name, no, nodes) => (func_name, *no, nodes),
        _ => return NodeValue::Empty,
    };
    // 関数を得る
    let info = NodeVarInfo { level: 1, no: func_no, name: func_name.clone() };
    // println!("@@context:{:?}", ctx.scopes.scopes[1]);
    // println!("@@本体:info={:?}", info);
    let func_value = match ctx.scopes.get_var_value(&info) { // 関数本体
        Some(v) => v,
        None => return NodeValue::Empty,
    };
    // println!("@@本体:{}", func_value.to_string());
    let meta = match ctx.scopes.get_var_meta(&info) { // メタ情報
        Some(v) => v,
        None => return NodeValue::Empty,
    };
    // println!("@@meta:{:?}", meta);
    // 関数の引数定義を得る
    let func_args: &Vec<SysArg> = match &meta.kind {
        NodeVarKind::UserFunc(args) => args,
        _ => return NodeValue::Empty,
    };
    // println!("@@args");
    // 関数スコープを作り、ローカル変数を登録する
    let mut scope = NodeScope::new();
    // 関数の引数を得る
    for (i, n) in arg_nodes.iter().enumerate() {
        match run_nodes(ctx, std::slice::from_ref(n)) {
            Ok(val) => {
                let name = &func_args[i].name;
                scope.set_var(name, val);
            },
            Err(err) => {
                ctx.throw_error(
                    NodeErrorKind::RuntimeError, NodeErrorLevel::Error, 
                    format!("『{}』の呼び出しでエラー。{}", func_name, err), 
                    node.pos);
                return NodeValue::Empty;
            }
        };
    }
    // 関数を実行
    ctx.scopes.push_local(scope);
    let tmp_return_level = ctx.return_level;
    ctx.return_level = ctx.callstack_level;
    if let NodeValue::CallFunc(name, _no, nodes) = func_value {
        // println!("@@@CALL:{}", nodes_to_string(&nodes, "\n"));
        match run_nodes(ctx, &nodes) {
            Ok(v) => v,
            Err(e) => {
                ctx.throw_runtime_error(format!("『{}』の呼び出しでエラー。{}", name, e), node.pos);
                NodeValue::Empty
            }
        };
    };
    let func_scope = ctx.scopes.pop_local().unwrap_or_default();
    if let Some(_level) = ctx.try_return {
        ctx.try_return = None;
    }
    ctx.return_level = tmp_return_level;
    let result = func_scope.get_var("それ");
    // println!("*** 関数のスコープ={:?}", func_scope);
    ctx.scopes.set_value_local_scope("それ", result.clone());
    result
}

fn run_let(ctx: &mut NodeContext, node: &Node) -> NodeValue {
    let let_value: &NodeValueParamLet = match &node.value {
        NodeValue::LetVar(ref let_value) => let_value,
        _ => return NodeValue::Empty,
    };
    let value_node:&Vec<Node> = &let_value.value_node;
    let value = run_nodes(ctx, value_node).unwrap_or(NodeValue::Empty);
    let info = let_value.var_info.clone();
    // let level = info.level;
    let name = &info.name;
    // println!("- let {}:L{}={:?}", name, level, value);
    ctx.scopes.set_value(info.level, name, value.clone());
    value
}

fn run_get_var(ctx: &mut NodeContext, node: &Node) -> Option<NodeValue> {
    let var_info: &NodeVarInfo = match &node.value {
        NodeValue::GetVar(ref var_info) => var_info,
        _ => return None,
    };
    
    // println!("- get {:?} = {:?}", var_info, v);
    ctx.get_var_value(var_info)
}

fn run_operator(ctx: &mut NodeContext, node: &Node) -> NodeValue {
    let op = match &node.value {
        NodeValue::Operator(op) => op,
        _ => return NodeValue::Empty,
    };
    let right = run_nodes(ctx, &op.nodes[1..=1]).unwrap_or(NodeValue::Empty);
    let left = run_nodes(ctx, &op.nodes[0..=0]).unwrap_or(NodeValue::Empty);
    match op.flag {
        '(' => left,
        '!' => NodeValue::B(!left.to_bool()),
        '+' => NodeValue::calc_plus(&left, &right),
        '結' => NodeValue::calc_plus_str(&left, &right), // 文字列加算
        '|' => NodeValue::calc_or(&left, &right), // または
        '&' => NodeValue::calc_and(&left, &right), // かつ
        '-' => NodeValue::calc_minus(&left, &right),
        '*' => NodeValue::calc_mul(&left, &right),
        '/' => NodeValue::calc_div(&left, &right),
        '%' => NodeValue::calc_mod(&left, &right),
        '=' => NodeValue::calc_eq(&left, &right),
        '≠' => NodeValue::calc_noteq(&left, &right),
        '>' => NodeValue::calc_gt(&left, &right),
        '≧' => NodeValue::calc_gteq(&left, &right),
        '<' => NodeValue::calc_lt(&left, &right),
        '≦' => NodeValue::calc_lteq(&left, &right),
        '^' => NodeValue::calc_pow(&left, &right),
        _ => {
            println!("[実行時エラー]未実装の演算子記号:『{}』", op.flag);
            NodeValue::Empty
        },
    }
}

fn run_array_create(ctx: &mut NodeContext, node: &Node) -> NodeValue {
    let mut val_array: Vec<NodeValue> = vec![];
    if let NodeValue::NodeList(nlist) = &node.value {
        for node in nlist.iter() {
            let opt_val = run_node(ctx, node);
            if let Some(val) = opt_val { val_array.push(val) }
        }
    }
    NodeValue::A(val_array)
}

fn run_array_let(ctx: &mut NodeContext, node: &Node) -> NodeValue {
    // 配列要素への代入
    let param_let = match &node.value {
        NodeValue::LetVar(param_let) => param_let,
        _ => { return NodeValue::Empty; }
    };
    let name = param_let.var_info.clone().name;
    let mut index_list: Vec<usize> = vec![];
    let let_value: NodeValue;
    let mut var: &mut NodeValue;
    {
        // 値を評価
        let value_node = &param_let.value_node;
        let_value = match run_node(ctx, &value_node[0]) {
            Some(v) => v.clone(),
            None => {
                let msg = format!("配列変数『{}』に代入で右辺の値が取得できませんでした。", name);
                ctx.throw_runtime_error(msg, node.pos);
                return NodeValue::Empty;
            }
        };
        // インデックスを得る
        let index_vec: &[Node] = &param_let.index_node;
        for (index_no, index_node) in index_vec.iter().enumerate() {
            let index = match run_node(ctx, index_node) {
                Some(v) => v.to_int(0),
                None => {
                    let msg = format!("配列変数『{}』の{}番目の要素番号が取得できません。", name, index_no + 1);
                    ctx.throw_runtime_error(msg, node.pos);
                    return NodeValue::Empty;
                }
            };
            index_list.push(index as usize);
        }
    }
    {
        // 変数を得る
        var = match ctx.scopes.get_var_value_mut(&param_let.var_info) {
            None => {
                let msg = format!("初期化されていない配列変数『{}』に代入しようとしました。", name);
                ctx.throw_runtime_error(msg, node.pos);
                return NodeValue::Empty;
            },
            Some(v) => v,
        };
    }
    {
        for (i, index_p) in index_list.iter().enumerate() {
            let index = *index_p;
            // last?
            if i == index_list.len() - 1 {
                if !var.set_array_index(index, let_value) {
                    let msg = format!("配列変数『{}』の代入に失敗しました。", name);
                    ctx.throw_runtime_error(msg, node.pos);
                    return NodeValue::Empty;
                }
                return var.clone();
            } else {
                var = match var.get_array_index_mut(index) {
                    Some(v) => v,
                    None => {
                        let msg = format!("配列変数『{}』の{}番目の要素が取得できませんでした。", name, i + 1);
                        ctx.throw_runtime_error(msg, node.pos);
                        return NodeValue::Empty;
                    }
                }
            }
        }
    }
    NodeValue::Empty
}

fn run_array_ref(ctx: &mut NodeContext, node: &Node) -> NodeValue {
    let mut val: NodeValue = NodeValue::Empty;
    if let NodeValue::NodeList(nlist) = &node.value {
        // 先頭が変数、残りが添字
        let (val_node, index_nodes) = match nlist.split_first() {
            Some(v) => v,
            None => return NodeValue::Empty,
        };
        let val_opt = run_node(ctx, val_node);
        match val_opt {
            Some(v) => val = v,
            None => {
                let msg = "配列参照のエラー".to_string();
                ctx.throw_runtime_error(msg, node.pos);
                return NodeValue::Empty
            }
        }
        // println!("@@@array_ref.var={:?}", val);
        // indexを得る
        for index_node in index_nodes.iter() {
            // println!("for.nlist={:?}", index_node);
            let index_val_opt = run_node(ctx, index_node);
            match index_val_opt {
                Some(index_val) => {
                    // 範囲外の要素は空とする
                    // println!("@@@array_ref.index={:?}", index_val);
                    val = val.get_array_index(index_val.to_int(0) as usize).unwrap_or(NodeValue::Empty);
                    // println!("@@@array_ref.val={:?}", val);
                },
                None => {
                    let msg = "配列参照のエラー".to_string();
                    ctx.throw_runtime_error(msg, node.pos);
                    return NodeValue::Empty
                }
            }
        }
    }
    val
}

// -----------------------------------------------
// eval
// -----------------------------------------------
#[derive(Debug,Clone)]
pub struct RunOption {
    pub use_sysfunc: bool,
    pub debug: bool,
    pub return_print_log: bool,
}
impl RunOption {
    pub fn normal() -> Self {
        Self { use_sysfunc: true, debug: false, return_print_log: false }
    }
    pub fn simple() -> Self {
        Self { use_sysfunc: false, debug: true, return_print_log: false }
    }
    pub fn print_log() -> Self {
        Self { use_sysfunc: true, debug: false, return_print_log: true }
    }
}

/// eval code
pub fn eval(code: &str, options: RunOption) -> Result<NodeValue,String> {
    // 意味解析器を初期化
    let mut context = NodeContext::new();
    context.set_filename("eval");
    if options.use_sysfunc {
        sys_function::register(&mut context);
    } else {
        sys_function_debug::register(&mut context);
    }
    // 字句解析
    let tokens = tokenizer::tokenize_test(code);
    // 意味解析
    let mut parser = parser::Parser::new_context(tokens, context);
    let nodes = match parser.parse() {
        Ok(nodes) => nodes,
        Err(e) => { return Err(e); }
    };
    // 構文解析で登録された関数や変数を引き継ぐ
    context = parser.context;
    // 戻り値として「表示」文のログを返す場合
    if options.return_print_log {
        return match run_nodes(&mut context, &nodes) {
            Ok(_) => Ok(NodeValue::S(String::from(context.print_log.trim_end()))),
            Err(e) => Err(e)
        };
    }
    run_nodes(&mut context, &nodes)
}

/// eval code with context (you can add functions, and set filename)
pub fn eval_context(ctx: &mut NodeContext, code: &str) -> Result<NodeValue,String> {
    // 字句解析
    let tokens = tokenizer::tokenize_test(code);
    // 意味解析
    let mut parser = parser::Parser::new_context(tokens, ctx.clone());
    let nodes = match parser.parse() {
        Ok(nodes) => nodes,
        Err(e) => { return Err(e); }
    };
    // 構文解析で登録された関数や変数を引き継ぐ
    *ctx = parser.context;
    match run_nodes(ctx, &nodes) {
        Ok(_) => Ok(NodeValue::S(String::from(ctx.print_log.trim_end()))),
        Err(e) => Err(e)
    }
}

/// 結果を文字列にする。エラーなら先頭に「!!」を付ける
fn eval_to_string(code: &str, options: RunOption) -> String {
    match eval(code, options) {
        Ok(v) => v.to_string(),
        Err(e) => format!("!!{}", e),
    }
}

pub fn eval_str(code: &str) -> String {
    eval_to_string(code, RunOption::normal())
}
pub fn eval_simple_str(code: &str) -> String {
    eval_to_string(code, RunOption::simple())
}
pub fn eval_print_str(code: &str) -> String {
    eval_to_string(code, RunOption::print_log())
}

pub fn indent_str(num: usize) -> String {
    let mut s = String::new();
    for _ in 0..num {
        s.push_str("  ");
    }
    s
}

#[cfg(test)]
mod test_runner {
    use super::*;

    #[test]
    fn test_if() {
        let res = eval_str("N=1;もしN=1ならば\n「OK」と表示;\n違えば\n「NG」と表示\nここまで;");
        assert_eq!(res, "OK");
    }
    #[test]
    fn test_print() {
        let res = eval_str("123と表示");
        assert_eq!(res, String::from("123"));
        let res = eval_str("「穏やかな心は体に良い」と表示");
        assert_eq!(res, String::from("穏やかな心は体に良い"));
    }

    #[test]
    fn test_debug_print() {
        let res = eval("123と表示", RunOption::simple());
        assert_eq!(res.unwrap_or(NodeValue::Empty).to_int(0), 123);
    }
    #[test]
    fn test_calc() {
        let res = eval_str("1+2と表示");
        assert_eq!(res, String::from("3"));
        let res = eval_str("1+2*3と表示");
        assert_eq!(res, String::from("7"));
        let res = eval_str("(1+2)*3と表示");
        assert_eq!(res, String::from("9"));
    }
    #[test]
    fn test_calc_check_operator() {
        let res = eval_str("1+2と表示");
        assert_eq!(res, String::from("3"));
        let res = eval_str("3*2と表示");
        assert_eq!(res, String::from("6"));
        let res = eval_str("3×2と表示");
        assert_eq!(res, String::from("6"));
        let res = eval_str("1÷2と表示");
        assert_eq!(res, String::from("0.5"));
        let res = eval_str("1/2と表示");
        assert_eq!(res, String::from("0.5"));
        let res = eval_str("2^3と表示");
        assert_eq!(res, String::from("8"));
        let res = eval_str("10%3と表示");
        assert_eq!(res, String::from("1"));
        let res = eval_str("10>3と表示");
        assert_eq!(res, String::from("真"));
        let res = eval_str("10<3と表示");
        assert_eq!(res, String::from("偽"));
        let res = eval_str("5>=5と表示");
        assert_eq!(res, String::from("真"));
        let res = eval_str("5<5と表示");
        assert_eq!(res, String::from("偽"));
        let res = eval_str("5<=5と表示");
        assert_eq!(res, String::from("真"));
        let res = eval_str("真&&真と表示");
        assert_eq!(res, String::from("真"));
        let res = eval_str("真 または 真と表示");
        assert_eq!(res, String::from("真"));
        let res = eval_str("真 かつ 偽と表示");
        assert_eq!(res, String::from("偽"));
        let res = eval_str("真||偽と表示");
        assert_eq!(res, String::from("真"));
        let res = eval_str("(1==1)&&(2==2)と表示");
        assert_eq!(res, String::from("真"));
        let res = eval_str("1+2*3と表示");
        assert_eq!(res, String::from("7"));
        let res = eval_str("1*2+3と表示");
        assert_eq!(res, String::from("5"));
        let res = eval_str("5%2+1と表示");
        assert_eq!(res, String::from("2"));
        let res = eval_str("5%2=1と表示");
        assert_eq!(res, String::from("真"));
    }
    #[test]
    fn test_string_ex() {
        let res = eval_str("A=123;「A={A}」と表示");
        assert_eq!(res, "A=123");
    }

    #[test]
    fn test_let_eval() {
        let res = eval_str("A=1に2を足す。Aを表示。");
        assert_eq!(res, "3");
        let res = eval_str("A=2に3を掛ける。Aを表示。");
        assert_eq!(res, "6");
    }

    #[test]
    fn test_calc_long() {
        let res = eval_str("(5から3を引く)を表示。");
        assert_eq!(res, "2");
        let res = eval_str("5*2+2+3を表示。");
        assert_eq!(res, "15");
    }

    #[test]
    fn test_dainyu() {
        let res = eval_str("10をAに代入。Aを表示。");
        assert_eq!(res, "10");
        let res = eval_str("5*3をAに代入。Aを表示。");
        assert_eq!(res, "15");
    }

    #[test]
    fn test_array() {
        let res = eval_str("A=[0,1,2,3];A[2]を表示。");
        assert_eq!(res, "2");
        let res = eval_str("A=[10,20,30];A[0]=30;A[0]を表示。");
        assert_eq!(res, "30");
        let res = eval_str("A=[[0,1],[2,3]];A[0][1]を表示。");
        assert_eq!(res, "1");
    }

    #[test]
    fn test_array_out_of_range() {
        assert_eq!(eval_str("A=[1,2];「[{A[5]}]」を表示。"), "[]");
        assert_eq!(eval_str("A=[1,2];「[{A[0-1]}]」を表示。"), "[]");
    }

    #[test]
    fn test_user_func_and_for() {
        let code = "●加算(AにBを)\n　　A+Bで戻る。\nここまで。\n2に3を加算して表示。";
        assert_eq!(eval_print_str(code), "5");
        assert_eq!(eval_print_str("Nを1から3まで繰り返す、Nを表示。"), "1\n2\n3");
        // コンテキストを指定した場合
        let mut ctx = NodeContext::new();
        sys_function::register(&mut ctx);
        assert_eq!(eval_context(&mut ctx, code).unwrap().to_string(), "5");
        ctx.print_log.clear();
        // 続けて実行した時も定義済みの関数を使える
        assert_eq!(eval_context(&mut ctx, "4に5を加算して表示。").unwrap().to_string(), "9");
    }

    #[test]
    fn test_string_ex_multi() {
        assert_eq!(eval_str("I=1;J=2;「{I}-{J}」を表示"), "1-2");
    }

    #[test]
    fn test_local_var() {
        let code = "●T(Nの)\nもし、N=1ならば\n変数のB=2\nここまで\n変数のC=3\nCを表示\nここまで\n0のT";
        assert_eq!(eval_print_str(code), "3");
        let code = "●T(Nの)\n2回\n回数を表示\nここまで\nここまで\n1のT";
        assert_eq!(eval_print_str(code), "1\n2");
        // 再帰呼び出しでも、現在の関数のローカル配列に代入する
        let code = "●T(Nの)\n変数のL=[0]\nL[0]=N\nもし、N=1ならば\n0のT\nここまで\nL[0]を表示\nここまで\n1のT";
        assert_eq!(eval_print_str(code), "0\n1");
    }

    #[test]
    fn test_if_subject() {
        for (cond, expected) in [("Aが5ならば", "偽"), ("Aが4ならば", "真"), ("Aが5でなければ", "真"), ("Aが4でなければ", "偽")] {
            let code = format!("A=4\nもし、{cond}「真」を表示。\n違えば「偽」を表示。");
            assert_eq!(eval_print_str(&code), expected, "{cond}");
        }
    }

    #[test]
    fn test_error_in_last_sentence() {
        assert!(eval_str("A=5;A[1]=3").starts_with("!!"));
    }

    #[test]
    fn test_surplus_without_newline() {
        assert!(eval_str("1 2 3を表示").starts_with("!!"));
        assert!(eval_str("1 2 3を表示\n").starts_with("!!"));
    }

    #[test]
    fn test_if_func_cond() {
        for (cond, expected) in [("Aが3以上ならば", "真"), ("Aが5以上ならば", "偽"), ("Aが3以下でなければ", "真"), ("Aが4と等しいならば", "真")] {
            let code = format!("A=4\nもし、{cond}「真」を表示。\n違えば「偽」を表示。");
            assert_eq!(eval_print_str(&code), expected, "{cond}");
        }
    }

    #[test]
    fn test_declare_without_value() {
        let code = "●T(Nの)\n変数のA\n変数のC=3\nA=N\n「{A}{C}」を表示\nここまで\n1のT";
        assert_eq!(eval_print_str(code), "13");
    }

    #[test]
    fn test_for_global_var_in_func() {
        let code = "I=0\n●T(Nの)\nIを1から2まで繰り返す\nIを表示\nここまで\nここまで\n0のT";
        assert_eq!(eval_print_str(code), "1\n2");
    }

    #[test]
    fn test_paren_func() {
        for (cond, expected) in [("(Aが3以上)ならば", "真"), ("(Aが5以上)ならば", "偽"), ("(Aが3以上)かつ(Aが5以下)ならば", "真")] {
            let code = format!("A=4\nもし、{cond}「真」を表示。\n違えば「偽」を表示。");
            assert_eq!(eval_print_str(&code), expected, "{cond}");
        }
        assert_eq!(eval_str("3と(4に5を足す)を掛けて表示"), "27");
        assert!(eval_str("(1 2)を表示").starts_with("!!"));
        assert!(eval_str("(1 2を表示").starts_with("!!"));
    }

    #[test]
    fn test_if_array_subject() {
        for (cond, expected) in [("A[0]が5ならば", "偽"), ("A[0]が1ならば", "真"), ("A[0]が5でなければ", "真"), ("[1]が[1]ならば", "真")] {
            let code = format!("A=[1]\nもし、{cond}\n「真」を表示\n違えば\n「偽」を表示\nここまで");
            assert_eq!(eval_print_str(&code), expected, "{cond}");
        }
    }

    #[test]
    fn test_if_surplus_in_cond() {
        for cond in ["Aを5ならば", "A 5ならば"] {
            let code = format!("A=1\nもし、{cond}\n3を足して表示\nここまで");
            assert!(eval_print_str(&code).starts_with("!!"), "{cond}");
        }
    }

    #[test]
    fn test_compare_word_with_variable() {
        for (cond, expected) in [("AがB以上ならば", "真"), ("AがB以下ならば", "偽"), ("AがB超ならば", "真"), ("AがB未満ならば", "偽")] {
            let code = format!("A=5;B=3\nもし、{cond}「真」を表示。\n違えば「偽」を表示。");
            assert_eq!(eval_print_str(&code), expected, "{cond}");
        }
    }

    #[test]
    fn test_return_array_with_josi() {
        assert_eq!(eval_str("●F\n[7]で戻る\nここまで\nA=F\nA[0]を表示"), "7");
    }

    #[test]
    fn test_array_literal_after_josi() {
        for (cond, expected) in [("Aが[1]ならば", "真"), ("Aが[0]ならば", "偽"), ("Aが[1]でなければ", "偽"),
            ("Aが[1,2]ならば", "偽"), ("B[0]が[1]ならば", "真"), ("B[1][0]が[2]ならば", "偽")] {
            let code = format!("A=[1];B=[[1],[3,4]]\nもし、{cond}「真」を表示。\n違えば「偽」を表示。");
            assert_eq!(eval_print_str(&code), expected, "{cond}");
        }
    }

    #[test]
    fn test_eq() {
        for (code, expected) in [
            ("「abc」=「xyz」", "偽"),
            ("「abc」=「abc」", "真"),
            ("1.5=1.2", "偽"),
            ("1.5=1.5", "真"),
            ("1=1.0", "真"),
            ("「5」=5", "真"),
            ("「abc」=0", "偽"),
            ("真=1", "真"),
        ] {
            assert_eq!(eval_str(&format!("A=({code});Aを表示")), expected, "{code}");
        }
        assert_eq!(eval_str("A=[1,2];B=[1,2];C=(A=B);Cを表示"), "真");
        assert_eq!(eval_str("A=[1,2];B=[1,3];C=(A=B);Cを表示"), "偽");
    }

    #[test]
    fn test_mod() {
        assert_eq!(eval_str("「7」を3で割余して表示"), "1");
        assert_eq!(eval_str("7を0で割余して表示"), "NaN");
        assert_eq!(eval_str("7%0を表示"), "NaN");
    }

    #[test]
    fn test_in_range() {
        for (n, expected) in [(0, "偽"), (1, "真"), (2, "真"), (3, "真"), (4, "偽")] {
            assert_eq!(eval_str(&format!("{n}が1から3の範囲内を表示")), expected, "{n}");
        }
    }

    #[test]
    fn test_renbun() {
        let res = eval_str("1に2を足して3を足して表示。");
        assert_eq!(res, "6");
        let res = eval_print_str("2回,1に2を足して表示。");
        assert_eq!(res, "3\n3");
    }
}
