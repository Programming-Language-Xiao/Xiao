# SQLite 静态组件

工程期 26.P1。职责是把 SQLite 绑定到 VM 与原生借读 ABI。默认关闭 `db-sqlite`，只用锁定的 bundled SQLite。核心 Runtime 不依赖本 crate。原生程序使用同一构建目录下包含核心的组合归档。构建命令和未覆盖边界见 [实施记录](../../../../docs/DevDocs/26-db-sqlite-impl.md)。
