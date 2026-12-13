# 托管中继模式部署指南（含当前服务器迁移）

本文基于当前源码整理，先区分两个状态：

- **当前服务器现状**：`/opt/rustdesk` 下的二进制 + systemd 部署，`hbbs/hbbr 1.1.16`，没有 21114 API/控制台，也没有 `relay-agent`。详见第零节。
- **本文其余章节的目标形态**：主服务器运行 `hbbs` + API/Web 控制台；中继节点运行 `hbbr`，由常驻 `relay-agent` 注册、心跳、接收配置并监督本地 hbbr。

> 注意：当前源码已包含安全修复。旧版 `docs/DEPLOY.md` 中关于“首个注册用户自动成为管理员且可远程注册”的描述已经过时；本文以当前源码为准。

---

## 零、当前服务器现状与迁移结论

根据 `docs/RustDesk 服务端部署文档记录.md` 的现场记录，当前服务器**还不是**本文目标形态：

| 项目 | 当前实际 |
|---|---|
| 部署方式 | 二进制 + systemd，非 Docker |
| 安装目录 | `/opt/rustdesk` |
| 版本 | `hbbs 1.1.16`、`hbbr 1.1.16` |
| 服务单元 | `rustdesksignal.service`、`rustdeskrelay.service` |
| API/控制台 | 未监听 21114，当前无法登录 Web 控制台 |
| 中继代理 | 未安装/未注册 `relay-agent` |
| 中继列表 | 启动日志 `relay-servers=[]`，当前使用本机 `hbbr`（21117/21119） |
| 日志 | `/var/log/rustdesk/signalserver.log`、`/var/log/rustdesk/relayserver.log` |

结论：

- 当前 `rustdeskrelay.service` 运行的是**本机 hbbr**，不是托管中继的 `relay-agent`。
- 当前没有 API/控制台，因此无法生成注册链接、查看中继节点或执行“加入轮询列表”。
- 要使用托管中继，必须先把主服务器升级到带 API/控制台的构建（本文源码版本 1.1.17），再在中继机器安装 `relay-agent`。
- 迁移前先备份 `/opt/rustdesk`（至少 `db_v2.sqlite3`、`id_ed25519`、`id_ed25519.pub`）和两个 systemd unit。
- 现场还观察到 hbbs 持有 UDP 51682，日志未说明用途；该端口号不符合 RustDesk 固定端口，判断为临时/内部 socket 的可能性更大。先用 `sudo ss -lunp | grep 51682` 确认它是否真的处于 LISTEN，再决定是否放行，不要预先写进防火墙规则。

迁移顺序：

1. 备份数据库、密钥和 systemd unit。
2. 替换 `hbbs`/`hbbr` 为带 API 的构建，保留 `db_v2.sqlite3` 与密钥文件。
3. 修改 `rustdesksignal.service` 的 `ExecStart`，在现有参数后追加 `--api-listen "[::]:21114" --api-db api_v1.sqlite3`；保留现有 `-k`/`KEY` 配置。详见第 2.2 节。
4. `rustdeskrelay.service` 本次不需要改，继续保留现有 `-k`/`KEY` 配置提供本机中继；托管中继节点由 `relay-agent` 以 `hbbr -p <端口> -k -` 启动。
5. 启动 `hbbs`，确认 21114 监听；创建首个管理员（见第三节）。
6. 配置 `public_host`，生成中继注册链接（见第四、五节）。
7. 在中继机器安装并注册 `relay-agent`（见第六、七节），再“加入轮询列表”（见第八节）。
8. 当前本机 `hbbr` 可以保留为本地中继；如果同一台机器再装 `relay-agent`，必须先停 `rustdeskrelay.service` 或改用不同端口，避免两个 hbbr 抢端口。

---

## 一、部署架构与网络要求

### 1.1 角色

- **主服务器**：`hbbs` + API/控制台，默认 API/控制台监听 21114。
- **中继节点**：独立 VPS/主机，运行 `relay-agent` + `hbbr`。
- **relay-agent**：出站连接主服务器 API，负责注册、心跳、状态上报、配置应用、监督本地 hbbr。
- **hbbr**：只负责中继配对与转发，不从内网主动连接主服务器。

文本流程：

```text
客户端 ──> 主服务器 hbbs(21116/21118)
              │
              ├── 下发中继地址
              │
              └── Relay 列表 / RELAY_SERVERS

relay-agent ──出站──> 主服务器 API(21114)
      │                 注册 / 心跳 / 配置下发
      └──监督──> 本地 hbbr(21117/21119)

客户端 ──> 中继节点 hbbr(21117/21119)
```

### 1.2 端口

主服务器：

| 端口 | 协议 | 用途 |
|---|---|---|
| 21114 | TCP | API + Web 控制台；relay-agent 注册/心跳访问此端口 |
| 21115 | TCP | NAT 类型测试 |
| 21116 | TCP + UDP | ID 注册、打洞信令；UDP 必须放行 |
| 21117 | TCP | 主服务器自带的本地 hbbr（如保留） |
| 21118 | TCP | WebSocket ID |
| 21119 | TCP | WebSocket 中继 |

中继节点：

| 端口 | 方向 | 用途 |
|---|---|---|
| 21114 → 主服务器 | 出站 | relay-agent 注册、心跳、拉取配置 |
| 21117 | 入站 | hbbr 中继数据面，默认端口，可改 |
| 21119 | 入站 | hbbr WebSocket 中继，默认 `HBBR_PORT + 2` |
| 80/443 | 出站 | 公网 IP 自检，可关闭 |

中继节点在 NAT 后也可以部署：`relay-agent` 是出站连接；但 21117/21119 必须从两端客户端可达，否则需要在路由器做端口转发。

---

## 二、主服务器部署

### 2.1 平台要求

- 预编译包要求 glibc ≥ 2.39（Ubuntu 24.04 / Debian 13 等）。
- 旧系统请按源码自行构建。
- 当前工作区源码不完整：`libs/hbb_common` 子模块为空，且缺少 `src/version.rs`，直接 `cargo build` 会失败。正式部署建议使用 Release 发布包，或在完整仓库中先恢复子模块并补齐缺失文件。
- 第 2.2 节替换二进制同样受此约束：新 `hbbs`/`hbbr` 必须与目标系统的 glibc 匹配，替换前先 `ldd ./hbbs` 确认。

### 2.2 当前服务器升级：`/opt/rustdesk` + systemd

现场是 `hbbs/hbbr 1.1.16` 的二进制 + systemd 部署，升级到带 API/控制台的目标形态按本节做，不要重新解压整包覆盖。

先备份：

```bash
sudo systemctl stop rustdesksignal rustdeskrelay
sudo cp -a /opt/rustdesk /opt/rustdesk.bak-$(date +%F)
sudo cp /etc/systemd/system/rustdesksignal.service /etc/systemd/system/rustdeskrelay.service /root/
```

用新构建覆盖二进制，保留 `db_v2.sqlite3`（含 `-wal`、`-shm`）、`id_ed25519`、`id_ed25519.pub`：

```bash
sudo install -m 0755 hbbs /opt/rustdesk/hbbs
sudo install -m 0755 hbbr /opt/rustdesk/hbbr
```

编辑 `/etc/systemd/system/rustdesksignal.service`，在现有参数后追加 API 参数，保留原有 `-k`/`KEY` 配置：

```ini
ExecStart=/opt/rustdesk/hbbs --api-listen "[::]:21114" --api-db api_v1.sqlite3
```

说明：

- `api_v1.sqlite3` 相对 `WorkingDirectory=/opt/rustdesk/`；首次启动会自动创建，它与账号体系绑定，与 `db_v2.sqlite3`（ID 库）是两套数据。
- `--api-listen off` 会关闭 API，此时没有控制台，也无法生成注册链接。
- 新构建若自带启动器（`rdsvc`、`start.sh`），可改由启动器接管，但必须先停用现有 systemd unit，否则两套方式会同时拉起 `hbbs`/`hbbr` 抢端口。

`rustdeskrelay.service` 这次不用动，它继续提供本机中继。只有决定让托管中继承担全部流量时，才按第八、十三节处理本机 hbbr。

```bash
sudo systemctl daemon-reload
sudo systemctl start rustdesksignal rustdeskrelay
sudo ss -ltnp | grep 21114
tail -f /var/log/rustdesk/signalserver.log
```

确认 21114 已监听、日志无数据库报错后，按第三节创建首个管理员。

回滚：停服务，恢复 `/opt/rustdesk.bak-*` 与备份的 unit 文件，`daemon-reload` 后启动。`id_ed25519` 一旦丢失，所有已分发密钥的客户端都会失效，备份不可省。

### 2.3 Linux 全新安装（env 包）

以下适用于没有现存部署的新机器，不适用于第 2.2 节的现场升级。

```bash
unzip rustdesk-server-pro-linux-*.zip
cd rustdesk-server-pro-linux-*
cp server.env.example server.env
```

编辑 `server.env`，建议至少明确：

```ini
HBBS_PORT=21116
HBBR_PORT=21117
API_PORT=21114
RELAY_SERVERS=relay1.example.com:21117,relay2.example.com:21117
```

说明：

- `RELAY_SERVERS` 是真正决定客户端分发的轮询列表，必须是**公网 IP 或可公网解析域名**。
- 非默认端口必须写成 `host:port`，且端口要与中继节点的 `HBBR_PORT` 一致。
- **注册中继节点不会自动加入轮询列表**，必须在控制台点“加入轮询列表”，或手工写入 `RELAY_SERVERS` 后重启主服务。

启动：

```bash
./start.sh
```

如受限网络导致启动自检失败：

```bash
TEST_HBBS=no ./start.sh
```

### 2.4 Docker 主服务器

一体镜像：

```bash
docker run -d --name rustdesk-pro \
  -p 21114:21114 -p 21115:21115 \
  -p 21116:21116 -p 21116:21116/udp \
  -p 21117:21117 -p 21118:21118 -p 21119:21119 \
  -v rustdesk-pro-data:/data \
  -e RELAY=rustdesk.example.com \
  ghcr.io/wirh/rustdesk-server-pro:latest
```

经典 compose 使用仓库根目录的 `docker-compose.yml`，把 `rustdesk.example.com:21117` 改成你的公网地址后：

```bash
docker compose up -d
```

Docker 限制：

- 控制台“加入轮询列表”只能实时生效到容器重启。
- 持久修改要改容器环境变量 `RELAY` 后重建容器。

---

## 三、首次创建管理员

当前源码下，注册默认关闭，且第一个账号只能在安全条件下创建。

### 3.1 推荐方式：SSH 端口转发 + 本机浏览器

在主服务器上建立端口转发：

```bash
ssh -L 21114:127.0.0.1:21114 user@server
```

然后在本机浏览器打开：

```text
http://127.0.0.1:21114/console/register
```

这样主服务器看到的来源是 `127.0.0.1`，允许创建首个管理员。

### 3.2 自动化方式

可设置环境变量 `ADMIN_BOOTSTRAP_TOKEN`，注册请求提交 `bootstrap_token` 字段。但注册页有验证码，直接调用 API 不如本机浏览器简单。

### 3.3 创建后行为

- 首个用户自动成为管理员。
- 之后普通注册默认关闭，如需开放由管理员在“服务器设置”里打开。
- 建议管理员先绑定 MFA，再开启全局强制 MFA。

---

## 四、主服务器控制台必填配置

登录后进入“服务器设置”，至少填写：

| 配置项 | 说明 |
|---|---|
| `public_host` | 主服务器公网地址，域名或 IP。生成注册链接要求此项非空。 |
| `api_url_override` | 可选。若 API 通过反向代理或 HTTPS 对外，填写对外 API 地址，例如 `https://api.example.com:21114`。 |
| `github_mirror` | 可选，仅允许 http(s) URL。 |

安全相关注意：

- 若 WebSocket 端口在反向代理后且代理不在本机，设置 `TRUSTED_PROXY_IPS=<代理IP>`，否则 `X-Real-IP` / `X-Forwarded-For` 会被忽略。
- 如需 HTTPS，启动参数带 `--tls-cert` 和 `--tls-key`；TLS 启用时会话 Cookie 会自动加 `Secure`。
- 若开启全局 MFA，未绑定用户只能访问 `/api/me` 与 MFA 绑定接口；客户端密码登录会被拒绝并改用 OIDC。
- `rdt_` API key 现在 30 天有效，改密、重置密码、开启 MFA 会吊销。
- 客户端 token 现在 30 天有效，过期需重新登录。
- `must_login` 在已配置 `API_DB_PATH` 但数据库文件缺失时会拒绝打洞，确保数据库路径稳定。

---

## 五、生成中继注册链接

在控制台进入中继/节点管理页，生成注册链接：

- 有效期 1–168 小时，默认 24 小时。
- 链接形如：

```text
http://<API地址>:21114/relay/register?token=rrt_...&key=<64hex>
```

链接包含一次性 token 和 32 字节 `link_key`，能领走服务器密钥对，必须当作最高敏感凭证处理：

- 只在生成时显示一次。
- 用完即删聊天记录、终端历史。
- 建议通过 HTTPS 或安全渠道传递。
- 若注册响应丢失，不要复用 nonce；代理会重新拉取 challenge。
- 链接被消耗但没拿到密钥时，删除控制台里的孤立节点后重新生成。

---

## 六、中继节点部署：Linux

### 6.1 准备

下载对应平台的中继包 `rustdesk-server-pro-relay-*`。ARM 软路由使用 `linux-aarch64-musl` 包。

建议固定安装目录，例如 `/opt/rustdesk-relay`：

```bash
mkdir -p /opt/rustdesk-relay
cd /opt/rustdesk-relay
unzip rustdesk-server-pro-relay-linux-*.zip
```

确认目录内有：

```text
relay-agent
hbbr
install-relay.sh
```

### 6.2 安装 systemd 服务

```bash
sudo ./install-relay.sh
```

该脚本会：

- 检查 `relay-agent` 与 `hbbr` 存在。
- 检查当前没有另一个 hbbr 在跑，避免抢端口。
- 创建 `/etc/systemd/system/rustdesk-relay-agent.service`。
- 服务名：`rustdesk-relay-agent`
- 工作目录固定为代理包目录。
- 若已有 `agent.json` 会自动启动服务；否则提示先注册。

若这台机器就是当前主服务器（`rustdeskrelay.service` 正在跑本机 hbbr），脚本会因检测到已有 hbbr 而退出。托管中继优先部署在独立机器；确需同机部署，见第十三节第 2 条。

### 6.3 注册节点

必须在包目录内执行：

```bash
cd /opt/rustdesk-relay
./relay-agent register --link '<控制台生成的完整链接>' \
  --name 'relay-bj-01' \
  --address 'relay1.example.com'
```

参数说明：

- `--link`：控制台生成的完整链接。
- 也可用 `--server` + `--token` + `--key` 三段式。
- `--name`：节点名，留空取主机名。
- `--address`：推荐填公网地址/域名；端口由配置下发管理，通常不用写端口。

注册成功后目录内会生成：

| 文件 | 说明 |
|---|---|
| `agent.json` | 节点凭证与同步状态，含 `link_key`，Linux 下 0600 |
| `relay.env` | hbbr 端口与限速配置 |
| `id_ed25519` | 服务端加密下发的私钥，0600 |
| `id_ed25519.pub` | 公钥，0644 |

### 6.4 启动服务

```bash
sudo systemctl start rustdesk-relay-agent
sudo systemctl status rustdesk-relay-agent
```

查看日志：

```bash
tail -f logs/relay-agent.log
journalctl -u rustdesk-relay-agent -f
```

查看节点状态：

```bash
./relay-agent info
```

不要手动启动 hbbr。被管中继只能由 `relay-agent` 拉起，否则会与代理监督的 hbbr 抢端口。

---

## 七、中继节点部署：Windows

1. 解压中继包到固定目录，例如 `C:\rustdesk-relay`。
2. 以管理员身份运行：

```bat
install-service.bat
```

3. 在同目录执行注册：

```bat
relay-agent.exe register --link "<控制台生成的完整链接>" --name relay-sh-01 --address relay2.example.com
```

4. 启动服务：

```bat
service.bat start
```

常用命令：

```bat
service.bat stop
service.bat restart
service.bat status
uninstall-service.bat
```

Windows 服务名：`RustDeskRelayAgent`，显示名 `RustDesk Relay Agent`。

Windows 下 `agent.json` 的 ACL 不会自动收紧，请把中继目录放在非共享位置。

---

## 八、把节点加入轮询列表

注册成功只建立管理关系，不会自动接流量。必须执行以下任一操作。

### 8.1 推荐：控制台操作

进入该中继节点详情页，点击“加入轮询列表”。

该操作会：

- 修改主服务器程序目录的 `server.env` 中 `RELAY_SERVERS`，重启后仍有效。
- 实时推给正在运行的 rendezvous 服务，无需重启。
- 若实时推送失败，文件仍写入，提示重启后生效。

要求节点地址是公网 IP 或可解析域名；私网 IP、loopback、link-local 地址会被拒绝。

当前 `/opt/rustdesk` + systemd 部署额外注意：`server.env` 写在二进制同目录，即 `/opt/rustdesk/server.env`，但现场 unit 的 `ExecStart=/opt/rustdesk/hbbs` 并不会加载它。实时推送当次生效；要让重启后仍保留，需在 unit 中加 `EnvironmentFile=/opt/rustdesk/server.env`，或直接把 `--relay-servers=...` 写进 `ExecStart`，然后 `sudo systemctl daemon-reload`。

### 8.2 手工方式

在主服务器 `server.env` 中写：

```ini
RELAY_SERVERS=relay1.example.com:21117,relay2.example.com:21117
```

然后重启主服务。`/opt/rustdesk` 部署重启 `rustdesksignal`（若 unit 已配置 `EnvironmentFile` 或启动参数已包含该值）；env 包启动器部署重启对应启动器，`rdsvc`/systemd 方式需要整服务重启，不能只重启 hbbs 进程。

---

## 九、配置下发与运行行为

控制台中继详情页可以修改：

- `HBBR_PORT`
- `LIMIT_SPEED`：降速后的单会话限速，默认 32 Mb/s
- `TOTAL_BANDWIDTH`：总带宽，默认 1024 Mb/s
- `SINGLE_BANDWIDTH`：单会话/单 IP 带宽，默认 128 Mb/s
- 远程重启 hbbr

规则：

- 留空表示使用 hbbr 默认值。
- `0` 不是合法值，服务端会拒绝。
- 端口变化：代理重启 hbbr，该节点上的中继会话会中断。
- 只改限速：通过 hbbr 回环控制台即时生效，不重启。
- 下发通过下一次心跳完成，最多约 20 秒。
- 心跳周期 20 秒，控制台按 90 秒无心跳判离线。
- 服务端时间偏差超过 5 分钟会拒绝心跳，务必开启 NTP。

公网 IP 上报：

- 代理启动时会检测自身公网 IP，并每小时重检。
- 默认依次尝试 `api.ipify.org`、`ifconfig.me`、`icanhazip.com`。
- 可设置 `RELAY_PUBLIC_IP_URLS` 覆盖；设为空字符串可关闭。
- 控制台地址显示优先级：注册地址 > 上报公网 IP > 心跳来源 IP。

---

## 十、客户端接入

控制台“生成客户端”页会显示四项配置：

- ID 服务器
- 中继服务器
- API 服务器
- 密钥

存量官方客户端可在“设置 → 网络”中填写：

- ID 服务器：`主服务器公网地址:21116`，默认 21116 可省略。
- 中继服务器：`relay1.example.com:21117` 或留空由 hbbs 分配。
- API 服务器：`http://<公网地址>:21114` 或你的 HTTPS 地址。
- 密钥：控制台展示的公钥内容。

注意：

- 迁移期间只要保留本机 `rustdeskrelay.service`，客户端原有中继地址 `主服务器:21117` 不用改；接入托管中继只是扩充轮询列表。
- 客户端自己填写的中继地址优先。
- 两端都没填时，使用 hbbs 分配的同一中继地址。
- 生成的客户端已预绑定配置。
- 由于安全修复后 `heartbeat`/`sysinfo` 要求有效客户端 token，旧版不携带 token 的客户端会失败；请确保客户端先登录账号。

---

## 十一、验证清单

部署完成后逐项确认：

```bash
# 主服务器（systemd 部署）
curl -I http://<主服务器>:21114/console/login
tail -f /var/log/rustdesk/signalserver.log
sudo ss -ltnp | grep -E '21114|21116|21117'

# 主服务器（env 包启动器部署）
# tail -f logs/hbbs.log

# 中继节点
sudo systemctl status rustdesk-relay-agent
cd /opt/rustdesk-relay && ./relay-agent info
tail -f logs/relay-agent.log logs/hbbr.out logs/hbbr.log
```

控制台确认：

- 主服务器启动日志里 `relay-servers=` 不再是空列表（现场当前为 `relay-servers=[]`）。
- 中继节点显示在线。
- 地址、监听端口、代理版本、hbbr 版本正常。
- 会话数与吞吐在真实中继连接后 3 秒以上能显示。
- 节点已在轮询列表中。

客户端确认：

- 能登录账号。
- 两端建立远控连接。
- 控制台审计日志显示该会话为“中继”。
- 密钥不一致的客户端走中继会被拒绝，直连不受影响。

hbbr 回环控制台可查看实时状态：

```bash
printf 'u' | nc 127.0.0.1 21117
```

---

## 十二、升级、吊销与重新注册

### 12.1 主服务器升级

`/opt/rustdesk` + systemd 部署：

```bash
sudo systemctl stop rustdesksignal rustdeskrelay
sudo cp -a /opt/rustdesk /opt/rustdesk.bak-$(date +%F)
# 用新 hbbs/hbbr 覆盖 /opt/rustdesk/ 下的二进制
sudo systemctl start rustdesksignal rustdeskrelay
tail -f /var/log/rustdesk/signalserver.log
```

env 包 + 启动器部署：

```bash
# 替换 hbbs/hbbr 后重启启动器创建的服务，unit 名称以安装脚本实际输出为准
sudo systemctl restart rustdesk-hbbs
```

两种方式都不要动 `db_v2.sqlite3` / `api_v1.sqlite3` 与密钥文件；`/opt/rustdesk` 下的 `-wal`、`-shm` 要与主库一起保留。若发布说明要求更新启动器，则同步替换 `start.sh`、`start.ps1`、`rdsvc.exe`，并确认没有同时保留两套启动方式。

Docker 升级：拉新镜像并重建容器，数据卷保留。

### 12.2 中继节点升级

代理只推配置和重启，不会推二进制。升级步骤：

```bash
sudo systemctl stop rustdesk-relay-agent
# 用新 hbbr / relay-agent 覆盖旧二进制
# 保留 agent.json、relay.env、id_ed25519、id_ed25519.pub、logs
sudo systemctl start rustdesk-relay-agent
```

该节点上的中继会话会中断几秒。先查发布说明确认该版本是否需要更新中继；有的版本服务端升级不需要动中继。

### 12.3 吊销

在控制台删除节点即吊销。服务端之后心跳返回 `revoked:true`：

- 代理停止心跳。
- hbbr 继续运行，不会自动停中继流量。

如要彻底停止该节点，需在中继机器上停服务：

```bash
sudo systemctl stop rustdesk-relay-agent
```

### 12.4 重新注册

如果要换链接重新注册：

1. 控制台删除旧节点。
2. 中继机器上删除 `agent.json`。
3. 生成新链接。
4. 重新执行 `relay-agent register --link ...`。

`relay-agent` 检测到已有 `agent.json` 会拒绝重复注册。

---

## 十三、最容易踩的坑

1. **注册不等于入轮询**：不点“加入轮询列表”或不改 `RELAY_SERVERS`，节点不会接流量。
2. **不要在受管中继上另起 hbbr**：会与代理抢端口，`install-relay.sh` 检测到已有 hbbr 会直接拒绝安装。现场主服务器的 `rustdeskrelay.service` 就是本机 hbbr；如果要在同一台机器上装 `relay-agent`，先 `sudo systemctl disable --now rustdeskrelay`，或让托管中继改用其他 `HBBR_PORT` 避开 21117/21119。
3. **必须保持工作目录固定**：所有凭证和密钥都在代理二进制同目录。
4. **时钟同步**：心跳时间戳偏差超过 5 分钟会被拒。
5. **注册链接泄露等于泄露服务器私钥领取权**：一次性、短有效期、用完即删。
6. **限速 0 不可用**：留空表示默认值。
7. **TLS 终止在反向代理时**：配置 `api_url_override` 为 https 地址；Cookie 的 `Secure` 属性依赖 hbbs 自身配置 `--tls-cert`，反向代理场景建议同时配置 HSTS 和 HTTP→HTTPS 跳转。
8. **API 库路径必须稳定**：当前修复后，已配置 `API_DB_PATH` 但文件缺失会导致 `must_login` fail-closed，所有未登录打洞会被拒。

---

## 十四、GitHub Actions 构建与 Release 产物

仓库通过 `.github/workflows/build.yaml` 在云端构建 Linux 二进制，并在版本 tag 推送时自动发布 GitHub Release。发布只提供下载文件，不包含自动部署；部署由运维人员按第 14.3 节手动完成。

### 14.1 触发方式与构建矩阵

| 触发方式 | 行为 |
|---|---|
| 推送版本 tag（如 `v1.1.17`） | 构建成功后自动创建 Release |
| Actions 页面手动运行（`workflow_dispatch`） | 执行构建、Docker、debian 打包等任务，不创建 Release |

构建在 `ubuntu-22.04` 上通过 `cross` 完成，矩阵包含四个 musl 目标：

| Release 产物名 | Rust target |
|---|---|
| `amd64` | `x86_64-unknown-linux-musl` |
| `arm64v8` | `aarch64-unknown-linux-musl` |
| `armv7` | `armv7-unknown-linux-musleabihf` |
| `i386` | `i686-unknown-linux-musl` |

构建前工作流会从 `src/database.rs` 的 DDL 生成编译期 `db_v2.sqlite3` 并重写 `.env`，这是 `sqlx` 宏类型检查所需，仓库中不需要保存该数据库文件。

每个目标上传 artifact `binaries-linux-<产物名>`，内含 `hbbs`、`hbbr`、`rustdesk-utils`。

### 14.2 Release 发布

`release` job 只在 tag 推送时运行，依赖 `build` 成功，并声明 `contents: write` 权限以创建 Release。四个架构各自打包后上传到同一个 Release：

- 资产名：`rustdesk-server-linux-<产物名>.zip`
- 压缩包内容：`hbbs`、`hbbr`、`rustdesk-utils`
- 状态：正式发布（非 draft）
- 页面地址：`https://github.com/<owner>/<repo>/releases/tag/<tag>`

下载示例：

```bash
curl -fLO https://github.com/e2ee2/rustdesk-server-pro/releases/download/v1.1.17/rustdesk-server-linux-amd64.zip
```

产物为 musl 静态链接，`ldd hbbs` 显示 `not a dynamic executable`，不依赖服务器 glibc 版本，可直接替换 `/opt/rustdesk` 下的同名文件。

### 14.3 用 Release 产物手动部署主服务器

适用于第零节记录的 `/opt/rustdesk` + systemd 部署。替换前确认 `id_ed25519`、`id_ed25519.pub`、`db_v2.sqlite3`（含 `-wal`、`-shm`）已在备份中；服务器需安装 `curl` 与 `unzip`。

```bash
# 1. 停服务并备份二进制、数据库、密钥与 unit
sudo systemctl stop rustdesksignal rustdeskrelay
sudo cp -a /opt/rustdesk /opt/rustdesk.bak-$(date +%F)
sudo cp /etc/systemd/system/rustdesksignal.service /etc/systemd/system/rustdeskrelay.service /root/

# 2. 下载并解压（-j 去掉压缩包内的架构目录前缀）
cd /tmp
curl -fLO https://github.com/e2ee2/rustdesk-server-pro/releases/download/v1.1.17/rustdesk-server-linux-amd64.zip
unzip -j -o rustdesk-server-linux-amd64.zip -d rustdesk-new

# 3. 只替换二进制，数据库与密钥保持不动
sudo install -m 0755 rustdesk-new/hbbs rustdesk-new/hbbr /opt/rustdesk/

# 4. 检查 unit 是否已带 API 参数
grep -n '^ExecStart' /etc/systemd/system/rustdesksignal.service

# 5. 启动并验证
sudo systemctl start rustdesksignal rustdeskrelay
curl -I http://127.0.0.1:21114/console/login
tail -f /var/log/rustdesk/signalserver.log
```

第 4 步输出若不含 `--api-listen`，需编辑 unit，在原有参数后追加（保留原有 `-k`/`KEY` 配置）：

```ini
ExecStart=/opt/rustdesk/hbbs --api-listen "[::]:21114" --api-db api_v1.sqlite3
```

保存后执行 `sudo systemctl daemon-reload`，再重新启动服务。

回滚：停服务，恢复 `/opt/rustdesk.bak-*` 中的 `hbbs`、`hbbr` 与备份的 unit 文件，`daemon-reload` 后启动。`id_ed25519` 一旦丢失，所有已分发密钥的客户端都会失效。

### 14.4 构建失败的常见原因

| 报错 | 原因与处理 |
|---|---|
| `cannot find message_proto in hbb_common` | `libs/hbb_common` 版本过新。`protos/message.proto` 自提交 `e6fe9c3` 起被移除，应使用 `3d6fb2c` 或更早且仍包含该模块的提交。 |
| `missing generics for struct axum::middleware::Next` / `function is expected to take 2 arguments` | 项目使用 axum 0.5。`Next` 必须写成 `Next<Body>`，且 `from_fn` 只接受 `(Request<Body>, Next<Body>)` 两个参数；状态需从 `Extension` 写入的请求扩展中读取。 |
| `the trait bound u64: Encode<'_, Sqlite> is not satisfied` | sqlx 0.6 的 SQLite 后端不支持 `u64`，时间戳按 `i64` 绑定。 |
| `cannot find trait Signature in crate signature` | `ed25519 1.5.0` 需要 `signature` 1.x，而 `ecdsa` 需要 2.x；`Cargo.lock` 必须同时保留 `signature 1.6.4` 与 `2.2.0` 两个版本，不要用 `cargo update` 重新统一。 |

### 14.5 只发布二进制时的 Docker 任务

工作流中的 Docker job 使用上游固定镜像名 `ghcr.io/wirh/rustdesk-server-pro`，fork 仓库没有该命名空间权限，tag 构建时 Docker job 会报：

```text
denied: permission_denied: The requested installation does not exist
```

该失败不影响 `build`、`release` 与 debian 包，Release 资产仍会正常生成，只是整体 run 显示为失败。只使用二进制时忽略这些 job 即可；如需 run 全绿，可给 Docker 相关 job 增加条件禁用。

---

## 参考文件

- `README.md:98-137`
- `relayagent/README.md:1-109`
- `docs/DEPLOY.md:541-552`
- `docs/DEPLOY.md:694-701`
- `docs/environment-variables.md:37-89`
- `.github/workflows/build.yaml:46-133`（构建矩阵与产物）
- `.github/workflows/build.yaml:237-275`（Release 发布）
- `Cargo.toml:32-35`（axum、sqlx 版本约束）
- `src/main.rs:24-28`（`--api-listen`、`--api-db`）
