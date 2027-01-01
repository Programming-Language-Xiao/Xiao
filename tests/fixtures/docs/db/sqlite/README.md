# SQLite 黄金夹具

工程期 27.DB。`memory.xiao.txt` 演示绑定和结果生命周期，`client.xiao.txt` 使用首个程序参数指定的全新本地文件，提交插入后回滚删除，再只读重开。`db_sqlite_tutorial.rs` 负责独占临时目录、授权与逐字节校验。预期退出 0，标准输出对应同名 `.stdout`（UTF-8、LF），无外部服务。
