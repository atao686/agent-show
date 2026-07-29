# Coding Report

新增四态关系 DTO 和 `build_capability_matrix`，Visibility 事实优先于 Definition 声明；未知 transport 不做兼容推断。Tauri 只读命令与前端 client/type 已接通。

变更：`src-tauri/src/lib.rs`、`src-tauri/src/desktop.rs`、`src/snapshot/{types,client}.ts`、`src/inventory/useInventory.ts`。
