# emx-outline — DEPRECATED（已过时）

本项目已废弃并归档，能力由 **[coreseekdev/rogo](https://github.com/coreseekdev/rogo)** 取代：

- tree-sitter 解析以 `ts` 命令形式内置进 rogo（feature `ts`），Tcl 层可直接
  `ts parse` / `ts query`；本仓 `parsers/*` 的 wasm 资产可经
  `rogo/scripts/import-emx-parsers.sh` 批量导入 p-root 的 `/lib/ts/`。
  （实测：41 主解析器 + 1 子解析器 + 3 查询文件全部可加载；含外部 scanner 的
  bash/js/markdown 解析通过；outline 用例已在 rogo 的 `outline` 工具复刻。）
- 上游 tree-sitter 主线（0.27+，wasmtime 48）已接管本仓历史 fork 的全部定制
  （原 PR #5336 由维护者接管落地）。

仓库仅作历史参考保留（archived，只读）。
