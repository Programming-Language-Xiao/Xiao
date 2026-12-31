# xiao-runtime-db

工程期 26，状态为草稿。本目录的职责是定义数据库运行时的公共契约。

四个内置数据库驱动共用授权、绝对期限、资源配额、脱敏错误及 SQL 值和结果存储。后端各自负责协议、会话和授权目标。接口为 Runtime 内部契约。D-NEXT-3 冻结值见 [27-DB-HOST 公共池与限额契约](../../../../docs/DevDocs/27-db-host-contract.md)。
