use std::path::Path;
use tree_sitter::{Parser, WasmStore};
use tree_sitter::wasmtime::Engine;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("emx-outline - tree-sitter markdown parser demo");
    println!("=========================================");

    // 创建 wasmtime engine
    let engine = Engine::default();

    // 创建 WasmStore
    let mut wasm_store = WasmStore::new(&engine)?;
    println!("Created WasmStore");

    // 加载 markdown parser wasm
    let md_wasm_path = Path::new("../tree-sitter-markdown/tree-sitter-markdown.wasm");
    let md_wasm_bytes = std::fs::read(md_wasm_path)?;
    let md_language = wasm_store.load_language("markdown", &md_wasm_bytes)?;
    println!("Loaded markdown language: {:?}", md_language);
    println!("Is markdown a wasm language? {}", md_language.is_wasm());

    // 创建 Parser 并设置 wasm store
    let mut parser = Parser::new();
    parser.set_wasm_store(wasm_store)?;
    println!("Set wasm store on parser");

    // 设置语言为 markdown
    parser.set_language(&md_language)?;
    println!("Set markdown language on parser");

    // 解析示例 markdown 文本
    let source_code = r#"
# Hello World

This is a **markdown** document.

## Features

- Item 1
- Item 2
- Item 3

```rust
fn main() {
    println!("Hello");
}
```

[link](https://example.com)
```
"#;

    let tree = parser.parse(source_code, None);
    let Some(tree) = tree else {
        return Err("Parse returned None".into());
    };

    // 打印解析树的根节点
    let root = tree.root_node();
    println!("\n=== Parse Tree ===");
    print_node(&root, source_code, 0);

    Ok(())
}

fn print_node(node: &tree_sitter::Node, source: &str, indent: usize) {
    let indent_str = "  ".repeat(indent);
    let kind = node.kind();
    let start = node.start_position();
    let end = node.end_position();

    // 如果是命名节点，打印节点信息
    if node.is_named() {
        println!("{}{} [{},{}]-[{},{}]", indent_str, kind, start.row, start.column, end.row, end.column);

        // 递归打印子节点
        let mut tree_cursor = node.walk();
        let mut cursor = node.children(&mut tree_cursor);
        while let Some(child) = cursor.next() {
            print_node(&child, source, indent + 1);
        }
    } else {
        // 匿名节点（如标点符号）
        let text = node.utf8_text(source.as_bytes()).unwrap_or("?");
        println!("{}{} '{}' [{},{}]", indent_str, kind, text, start.row, start.column);
    }
}