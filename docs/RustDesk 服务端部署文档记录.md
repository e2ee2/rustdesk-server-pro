当前 RustDesk 服务端部署在 `/opt/rustdesk`，由 systemd 管理，采用 `hbbs` 信号服务 + `hbbr` 中继服务的二进制部署方式。未发现相关 Docker 容器或 RustDesk 镜像，从现场证据看不是容器化部署。

**安装情况**

- 安装目录：`/opt/rustdesk`
- 主要文件：`hbbs`、`hbbr`、`rustdesk-utils`、`db_v2.sqlite3`、`db_v2.sqlite3-wal`、`db_v2.sqlite3-shm`、`id_ed25519`、`id_ed25519.pub`
- 版本：
  - `hbbs 1.1.16`
  - `hbbr 1.1.16`
- 未在 PATH 中发现 `rustdesk`、`hbbs`、`hbbr` 全局命令，服务通过绝对路径启动。
- Docker 检查结果：`docker ps -a` 与 `docker images` 均未发现 RustDesk 相关容器或镜像。

**运行状态**

- `hbbs`：运行中，PID `939382`，进程为 `/opt/rustdesk/hbbs`
- `hbbr`：运行中，PID `939456`，进程为 `/opt/rustdesk/hbbr`
- 两个服务均自 `2026-12-09 15:48:42 CST` 起持续运行。
- systemd 服务状态：
  - `rustdesksignal.service`：`active (running)`，已设置 `enabled`，开机自启
  - `rustdeskrelay.service`：`active (running)`，已设置 `enabled`，开机自启
- 服务单元文件位置：
  - `/etc/systemd/system/rustdesksignal.service`
  - `/etc/systemd/system/rustdeskrelay.service`
- 两个服务均配置 `Restart=always`、`RestartSec=10`、`User=root`、`Group=root`、`LimitNOFILE=1000000`。

**systemd 服务配置**

- ```
  rustdesksignal.service
  ```

  - `ExecStart=/opt/rustdesk/hbbs`
  - `WorkingDirectory=/opt/rustdesk/`
  - 标准输出日志：`/var/log/rustdesk/signalserver.log`
  - 标准错误日志：`/var/log/rustdesk/signalserver.error`

- ```
  rustdeskrelay.service
  ```

  - `ExecStart=/opt/rustdesk/hbbr`
  - `WorkingDirectory=/opt/rustdesk/`
  - 标准输出日志：`/var/log/rustdesk/relayserver.log`
  - 标准错误日志：`/var/log/rustdesk/relayserver.error`

**监听端口**

- ```
  hbbs
  ```

   监听：

  - TCP `21116`：RustDesk 信号主端口
  - UDP `21116`：RustDesk 信号主端口
  - TCP `21115`：NAT 测试额外端口
  - TCP `21118`：WebSocket 信号端口
  - UDP `51682`：`hbbs` 进程持有的 UDP 端口，日志中未明确标注用途

- ```
  hbbr
  ```

   监听：

  - TCP `21117`：中继服务端口
  - TCP `21119`：WebSocket 中继端口

- 当前存在活跃连接：`hbbs` 在 `21116`、`21118` 上有ESTABLISHED连接，`hbbr` 在 `21119` 上有多个ESTABLISHED连接。

**基本配置与活动情况**

- 数据库使用 `./db_v2.sqlite3`，对应实际文件为 `/opt/rustdesk/db_v2.sqlite3`，WAL/SHM 文件在持续更新。
- 日志显示已配置固定 Key，且 `id_ed25519.pub` 与启动日志中的 Key 一致；此处对 Key 做脱敏，不在结果中展示完整值。
- 启动日志显示：`rendezvous-servers=[]`、`relay-servers=[]`，未配置外部信号服务器或外部中继服务器。
- `ALWAYS_USE_RELAY=N`，未强制所有连接走中继。
- 中继限速配置：
  - `DOWNGRADE_THRESHOLD: 0.66`
  - `DOWNGRADE_START_CHECK: 1800s`
  - `LIMIT_SPEED: 32Mb/s`
  - `TOTAL_BANDWIDTH: 1024Mb/s`
  - `SINGLE_BANDWIDTH: 128Mb/s`
- 日志中有近期客户端公钥更新、IP 变更和中继请求记录，说明该服务近期有实际客户端活动。

