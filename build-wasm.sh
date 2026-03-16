#!/bin/bash
# 构建 tree-sitter-markdown wasm parser
# 使用 wasi-sdk 将 tree-sitter parser 编译为 wasm 格式

set -e

WASI_SDK_PATH="${WASI_SDK_PATH:-/opt/wasi-sdk/wasi-sdk-30.0-x86_64-windows}"
CLANG="${WASI_SDK_PATH}/bin/clang.exe"

# 项目路径
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
TREE_SITTER_MD="${SCRIPT_DIR}/../tree-sitter-markdown"

# 检查 wasi-sdk
if [ ! -f "$CLANG" ]; then
    echo "Error: WASI SDK clang not found at $CLANG"
    echo "Please set WASI_SDK_PATH environment variable"
    exit 1
fi

echo "Building tree-sitter-markdown.wasm..."

# 编译 tree-sitter-markdown (包含 external scanner)
"$CLANG" \
  --target=wasm32-unknown-wasi \
  -o "${TREE_SITTER_MD}/tree-sitter-markdown.wasm" \
  -fPIC -shared -Os \
  -Wl,--export=tree_sitter_markdown \
  -Wl,--export=tree_sitter_markdown_external_scanner_create \
  -Wl,--export=tree_sitter_markdown_external_scanner_destroy \
  -Wl,--export=tree_sitter_markdown_external_scanner_scan \
  -Wl,--export=tree_sitter_markdown_external_scanner_serialize \
  -Wl,--export=tree_sitter_markdown_external_scanner_deserialize \
  -Wl,--allow-undefined \
  -Wl,--no-entry \
  -nostdlib \
  -fno-exceptions \
  -fvisibility=hidden \
  -I "${TREE_SITTER_MD}/tree-sitter-markdown/src" \
  "${TREE_SITTER_MD}/tree-sitter-markdown/src/parser.c" \
  "${TREE_SITTER_MD}/tree-sitter-markdown/src/scanner.c"

echo "Building tree-sitter-markdown-inline.wasm..."

# 编译 tree-sitter-markdown-inline (包含 external scanner)
"$CLANG" \
  --target=wasm32-unknown-wasi \
  -o "${TREE_SITTER_MD}/tree-sitter-markdown-inline.wasm" \
  -fPIC -shared -Os \
  -Wl,--export=tree_sitter_markdown_inline \
  -Wl,--export=tree_sitter_markdown_inline_external_scanner_create \
  -Wl,--export=tree_sitter_markdown_inline_external_scanner_destroy \
  -Wl,--export=tree_sitter_markdown_inline_external_scanner_scan \
  -Wl,--export=tree_sitter_markdown_inline_external_scanner_serialize \
  -Wl,--export=tree_sitter_markdown_inline_external_scanner_deserialize \
  -Wl,--allow-undefined \
  -Wl,--no-entry \
  -nostdlib \
  -fno-exceptions \
  -fvisibility=hidden \
  -I "${TREE_SITTER_MD}/tree-sitter-markdown-inline/src" \
  "${TREE_SITTER_MD}/tree-sitter-markdown-inline/src/parser.c" \
  "${TREE_SITTER_MD}/tree-sitter-markdown-inline/src/scanner.c"

echo ""
echo "Build complete!"
ls -la "${TREE_SITTER_MD}"/*.wasm
