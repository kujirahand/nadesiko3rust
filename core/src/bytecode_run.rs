use crate::bytecode_gen::*;
use crate::node::*;

/// バイトコードを実行する
pub fn run(items: &mut BytecodeItems) -> Result<NodeValue, String> {
    items.index = 0;
    while items.index < items.codes.len() {
        let code = &items.codes[items.index];
        match code {
            Bytecode::Nop | Bytecode::DebugInfo(..) => {},
            Bytecode::ConstInt(v) => items.stack.push(NodeValue::I(*v)),
            Bytecode::ConstFloat(v) => items.stack.push(NodeValue::F(*v)),
            Bytecode::ConstBool(v) => items.stack.push(NodeValue::B(*v)),
            Bytecode::ConstStr(id) => {
                let s = items.get_string(*id);
                items.stack.push(NodeValue::S(s));
            },
            Bytecode::LetVarGlobal(id) => {
                let name = items.get_string(*id);
                match items.stack.pop() {
                    Some(v) => { items.global_vars.insert(name, v); },
                    None => { items.errors.push("[system] stack not enough".to_string()); }
                }
            },
            Bytecode::GetVarGlobal(id) => {
                let name = items.get_string(*id);
                let v = match items.global_vars.get(&name) {
                    Some(v) => v.clone(),
                    None => NodeValue::Empty,
                };
                items.stack.push(v);
            }
            _ => { println!("[ERROR] not implment {:?}", code); },
        }
        items.index += 1;
    }
    Ok(NodeValue::Empty)
}

#[cfg(test)]
mod test_bytecode {
    use super::*;
    use crate::parser::{tokenize_test, Parser};

    #[test]
    fn test_let() {
        let nodes = Parser::new(tokenize_test("A=30;B=「abc」")).parse().unwrap();
        let mut items = generate(&nodes).unwrap();
        run(&mut items).unwrap();
        assert_eq!(items.global_vars["A"].to_int(0), 30);
        assert_eq!(items.global_vars["B"].to_string(), "abc");
    }
}
