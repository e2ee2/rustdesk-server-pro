// rdsvc — Windows service host for rustdesk-server-pro.
//
// hbbs.exe / hbbr.exe are plain console programs and do not speak the
// Windows Service Control Manager (SCM) protocol, so they cannot be
// registered with sc.exe directly (start would fail with error 1053).
// rdsvc.exe is the thin service that SCM talks to: it reads the same
// server.env as start.ps1, launches hbbr + hbbs with the same command
// lines start.ps1 builds, restarts a child that dies unexpectedly, and
// stops both children when the service is stopped.
//
// Usage:
//
//	rdsvc.exe            run as the service (only valid under SCM)
//	rdsvc.exe install    register the service (needs admin)
//	rdsvc.exe uninstall  stop + remove the service (needs admin)
//	rdsvc.exe start      start the service
//	rdsvc.exe stop       stop the service
//	rdsvc.exe restart    stop (if running) + start
//	rdsvc.exe status     print the service state
package main

import (
	"bufio"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"sync"
	"time"

	"golang.org/x/sys/windows"
	"golang.org/x/sys/windows/svc"
	"golang.org/x/sys/windows/svc/mgr"
)

const svcName = "RustDeskPro"
const svcDisplay = "RustDesk Server Pro"
const svcDesc = "RustDesk 服务端（hbbs + hbbr），由 rdsvc.exe 宿主。账号控制台/API 与中继服务。"

// ---------------------------------------------------------------------------
// paths + logging

func exeDir() string {
	exe, err := os.Executable()
	if err != nil {
		return "."
	}
	return filepath.Dir(exe)
}

var logMu sync.Mutex

func svcLog(format string, a ...interface{}) {
	logMu.Lock()
	defer logMu.Unlock()
	dir := filepath.Join(exeDir(), "logs")
	_ = os.MkdirAll(dir, 0o755)
	f, err := os.OpenFile(filepath.Join(dir, "rdsvc.log"),
		os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o644)
	if err != nil {
		return
	}
	defer f.Close()
	line := time.Now().Format("2006-01-02 15:04:05") + " " +
		fmt.Sprintf(format, a...) + "\r\n"
	_, _ = f.WriteString(line)
}

// ---------------------------------------------------------------------------
// server.env — same parsing rules as start.ps1: KEY=value lines, '#'
// comments and blank lines skipped, empty values never override a
// default, one pair of surrounding quotes stripped.

type serverConfig struct {
	hbbsPort      string
	hbbrPort      string
	apiPort       string
	relayServers  string
	consoleListen string
	tlsCert       string
	tlsKey        string
}

func loadConfig(dir string) serverConfig {
	cfg := serverConfig{hbbsPort: "21116", hbbrPort: "21117", apiPort: "21114"}
	f, err := os.Open(filepath.Join(dir, "server.env"))
	if err != nil {
		return cfg
	}
	defer f.Close()
	sc := bufio.NewScanner(f)
	sc.Buffer(make([]byte, 64*1024), 64*1024)
	for sc.Scan() {
		line := strings.TrimSpace(sc.Text())
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		idx := strings.Index(line, "=")
		if idx <= 0 {
			continue
		}
		key := strings.TrimSpace(line[:idx])
		val := strings.TrimSpace(line[idx+1:])
		if val == "" {
			continue
		}
		if len(val) >= 2 {
			first, last := val[0], val[len(val)-1]
			if (first == '"' && last == '"') || (first == '\'' && last == '\'') {
				val = val[1 : len(val)-1]
			}
		}
		switch key {
		case "HBBS_PORT":
			cfg.hbbsPort = val
		case "HBBR_PORT":
			cfg.hbbrPort = val
		case "API_PORT":
			cfg.apiPort = val
		case "RELAY_SERVERS":
			cfg.relayServers = val
		case "CONSOLE_LISTEN":
			cfg.consoleListen = val
		case "TLS_CERT":
			cfg.tlsCert = val
		case "TLS_KEY":
			cfg.tlsKey = val
		}
	}
	return cfg
}

func (c serverConfig) hbbrArgs() []string {
	// v37: -k - makes hbbr load the server keypair (id_ed25519) and
	// refuse clients presenting a different key. Without -k, hbbr
	// validates no keys at all (upstream default).
	return []string{"-p", c.hbbrPort, "-k", "-"}
}

// waitForKeyFile waits until the server keypair (id_ed25519) exists in
// dir, or the service stops. hbbr -k - loads that file — and would
// GENERATE a fresh keypair if it were missing — so hbbr must never
// start before hbbs has created it. Returns false on timeout.
func waitForKeyFile(dir string, stop <-chan struct{}) bool {
	deadline := time.Now().Add(30 * time.Second)
	for {
		if _, err := os.Stat(filepath.Join(dir, "id_ed25519")); err == nil {
			return true
		}
		select {
		case <-stop:
			return false
		default:
		}
		if time.Now().After(deadline) {
			return false
		}
		time.Sleep(100 * time.Millisecond)
	}
}

func (c serverConfig) hbbsArgs() []string {
	args := []string{"-p", c.hbbsPort, "--api-listen", "[::]:" + c.apiPort}
	if c.relayServers != "" {
		args = append(args, "--relay-servers", c.relayServers)
	}
	if c.consoleListen != "" {
		args = append(args, "--console-listen", c.consoleListen)
	}
	if c.tlsCert != "" {
		args = append(args, "--tls-cert", c.tlsCert, "--tls-key", c.tlsKey)
	}
	return args
}

// ---------------------------------------------------------------------------
// child supervision

type supervisor struct {
	dir  string
	cfg  serverConfig
	stop chan struct{}
	mu   sync.Mutex
	cond *sync.Cond
	cmds map[string]*exec.Cmd
	// hold: a child named here must not be (re)started. Set while a
	// staged-update swap stops the children to replace their exes.
	hold map[string]bool
	// expectExit: the child's current process was killed on purpose
	// (a staged-update swap), so its exit is not "unexpected".
	expectExit map[string]bool
	// swapMu serializes staged-update swap cycles between the two
	// child loops.
	swapMu sync.Mutex
}

func newSupervisor(dir string) *supervisor {
	s := &supervisor{
		dir:        dir,
		cfg:        loadConfig(dir),
		stop:       make(chan struct{}),
		cmds:       make(map[string]*exec.Cmd),
		hold:       make(map[string]bool),
		expectExit: make(map[string]bool),
	}
	s.cond = sync.NewCond(&s.mu)
	return s
}

func (s *supervisor) stopped() bool {
	select {
	case <-s.stop:
		return true
	default:
		return false
	}
}

// applyStagedUpdates swaps in binaries staged by the console's
// one-click update (hbbs.exe.new / hbbr.exe.new). A running child's
// exe is locked on Windows, so a swap first holds BOTH children,
// stops the ones whose exe is being replaced, waits for them to be
// reaped, and only then renames; the child loops restart them
// afterwards (hbbs first — the hbbr loop waits for hbbs to be up).
// A failed rename is only logged; the old binary is restarted and
// the next swap retries. The staged marker (update/staged.json) is
// dropped once neither .new file remains. Both child loops call
// this, so swap cycles are serialized on swapMu.
func (s *supervisor) applyStagedUpdates() {
	s.swapMu.Lock()
	defer s.swapMu.Unlock()
	var pending []string
	for _, name := range []string{"hbbs.exe", "hbbr.exe"} {
		if _, err := os.Stat(filepath.Join(s.dir, name+".new")); err == nil {
			pending = append(pending, name)
		}
	}
	if len(pending) == 0 {
		s.dropStagedMarker()
		return
	}
	// Hold both children so neither loop restarts one mid-swap,
	// then stop the running children whose exe will be replaced.
	s.mu.Lock()
	for _, name := range []string{"hbbs.exe", "hbbr.exe"} {
		s.hold[name] = true
	}
	for _, name := range pending {
		if cmd, ok := s.cmds[name]; ok && cmd.Process != nil {
			s.expectExit[name] = true
			_ = cmd.Process.Kill()
		}
	}
	s.mu.Unlock()
	// Wait until the killed children are reaped (their cmds entries
	// are removed by the child loops). On timeout, proceed anyway:
	// the rename then fails, is logged, and the old binary restarts.
	deadline := time.Now().Add(15 * time.Second)
	for time.Now().Before(deadline) {
		s.mu.Lock()
		reaped := true
		for _, name := range pending {
			if _, ok := s.cmds[name]; ok {
				reaped = false
			}
		}
		s.mu.Unlock()
		if reaped {
			break
		}
		if s.stopped() {
			break
		}
		time.Sleep(100 * time.Millisecond)
	}
	for _, name := range pending {
		staged := filepath.Join(s.dir, name+".new")
		if err := os.Rename(staged, filepath.Join(s.dir, name)); err != nil {
			svcLog("应用暂存更新失败 %s: %v（下次重启再试）", name, err)
			continue
		}
		svcLog("已应用暂存更新：%s", name)
	}
	s.dropStagedMarker()
	s.mu.Lock()
	for _, name := range []string{"hbbs.exe", "hbbr.exe"} {
		delete(s.hold, name)
	}
	s.cond.Broadcast()
	s.mu.Unlock()
}

func (s *supervisor) dropStagedMarker() {
	if _, err := os.Stat(filepath.Join(s.dir, "hbbs.exe.new")); err == nil {
		return
	}
	if _, err := os.Stat(filepath.Join(s.dir, "hbbr.exe.new")); err == nil {
		return
	}
	_ = os.Remove(filepath.Join(s.dir, "update", "staged.json"))
}

// waitNotHeld parks a child loop while a staged-update swap holds
// the child, until the swap releases it or the service stops.
func (s *supervisor) waitNotHeld(name string) {
	s.mu.Lock()
	defer s.mu.Unlock()
	for s.hold[name] && !s.stopped() {
		s.cond.Wait()
	}
}

// waitHbbsRunning parks the hbbr loop until hbbs is up, so after a
// staged-update swap the children restart hbbs-first (hbbs also
// creates id_ed25519, which hbbr -k - needs). Times out after 15 s
// so hbbr is never blocked forever.
func (s *supervisor) waitHbbsRunning() {
	deadline := time.Now().Add(15 * time.Second)
	for time.Now().Before(deadline) {
		if s.stopped() {
			return
		}
		s.mu.Lock()
		_, ok := s.cmds["hbbs.exe"]
		s.mu.Unlock()
		if ok {
			return
		}
		time.Sleep(100 * time.Millisecond)
	}
}

// runChild starts one child and keeps it alive: an unexpected exit is
// logged and the child is restarted after a short delay, until the
// service itself is stopped.
func (s *supervisor) runChild(name string, args []string) {
	exe := filepath.Join(s.dir, name)
	for {
		if s.stopped() {
			return
		}
		s.applyStagedUpdates()
		s.waitNotHeld(name)
		if s.stopped() {
			return
		}
		// hbbs first: after a staged-update swap both loops are
		// released together, so hbbr waits until hbbs is up.
		if name == "hbbr.exe" {
			s.waitHbbsRunning()
			if s.stopped() {
				return
			}
		}
		// v37: hbbr -k - would generate its own keypair if
		// id_ed25519 did not exist yet, diverging from hbbs.
		// Never start hbbr before the key file exists; wait for
		// hbbs to create it (fresh install) or retry later.
		if name == "hbbr.exe" && !waitForKeyFile(s.dir, s.stop) {
			if s.stopped() {
				return
			}
			svcLog("hbbr 未启动：id_ed25519 在 30 秒内未出现（等 hbbs 先创建密钥；10 秒后重试）")
			select {
			case <-s.stop:
				return
			case <-time.After(10 * time.Second):
			}
			continue
		}
		cmd := exec.Command(exe, args...)
		cmd.Dir = s.dir
		cmd.Env = append(os.Environ(), "TEST_HBBS=no")
		out, err := os.OpenFile(
			filepath.Join(s.dir, "logs", "rdsvc-"+name+".log"),
			os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o644)
		if err == nil {
			cmd.Stdout = out
			cmd.Stderr = out
		}
		if err := cmd.Start(); err != nil {
			svcLog("%s 启动失败: %v（10 秒后重试）", name, err)
			if out != nil {
				out.Close()
			}
			select {
			case <-s.stop:
				return
			case <-time.After(10 * time.Second):
			}
			continue
		}
		s.mu.Lock()
		s.cmds[name] = cmd
		s.mu.Unlock()
		svcLog("%s 已启动 pid=%d args=%s", name, cmd.Process.Pid,
			strings.Join(args, " "))
		waitErr := cmd.Wait()
		if out != nil {
			out.Close()
		}
		s.mu.Lock()
		delete(s.cmds, name)
		expected := s.expectExit[name]
		delete(s.expectExit, name)
		s.mu.Unlock()
		if s.stopped() {
			return
		}
		if expected {
			// Killed by a staged-update swap: loop at once; the
			// swap holds this child until the new binary is in
			// place (see waitNotHeld).
			continue
		}
		svcLog("%s 意外退出: %v（3 秒后重启）", name, waitErr)
		select {
		case <-s.stop:
			return
		case <-time.After(3 * time.Second):
		}
	}
}

func (s *supervisor) shutdown() {
	close(s.stop)
	s.mu.Lock()
	defer s.mu.Unlock()
	// Wake child loops parked in waitNotHeld so they can exit.
	s.cond.Broadcast()
	for name, cmd := range s.cmds {
		if cmd.Process != nil {
			svcLog("停止 %s pid=%d", name, cmd.Process.Pid)
			_ = cmd.Process.Kill()
		}
	}
}

// ---------------------------------------------------------------------------
// SCM handler

type rdService struct{}

func (rdService) Execute(_ []string, r <-chan svc.ChangeRequest,
	changes chan<- svc.Status) (bool, uint32) {
	changes <- svc.Status{State: svc.StartPending}
	sup := newSupervisor(exeDir())
	// v37: hbbs first — it creates id_ed25519 on startup, and the
	// hbbr child waits for that file before starting (see runChild).
	go sup.runChild("hbbs.exe", sup.cfg.hbbsArgs())
	go sup.runChild("hbbr.exe", sup.cfg.hbbrArgs())
	changes <- svc.Status{
		State:   svc.Running,
		Accepts: svc.AcceptStop | svc.AcceptShutdown,
	}
	svcLog("服务已启动（hbbr 端口 %s，hbbs 端口 %s，API 端口 %s）",
		sup.cfg.hbbrPort, sup.cfg.hbbsPort, sup.cfg.apiPort)
	for req := range r {
		switch req.Cmd {
		case svc.Interrogate:
			changes <- req.CurrentStatus
		case svc.Stop, svc.Shutdown:
			svcLog("收到停止请求，正在停止子进程")
			changes <- svc.Status{State: svc.StopPending}
			sup.shutdown()
			// Give the Wait() calls a moment to reap the children.
			time.Sleep(500 * time.Millisecond)
			changes <- svc.Status{State: svc.Stopped}
			svcLog("服务已停止")
			return false, 0
		}
	}
	return false, 0
}

// ---------------------------------------------------------------------------
// install / uninstall / control — thin wrappers over svc/mgr

func connectMgr() (*mgr.Mgr, error) {
	m, err := mgr.Connect()
	if err != nil {
		return nil, fmt.Errorf("连接服务管理器失败（请以管理员身份运行）: %w", err)
	}
	return m, nil
}

func doInstall() error {
	exe, err := os.Executable()
	if err != nil {
		return err
	}
	m, err := connectMgr()
	if err != nil {
		return err
	}
	defer m.Disconnect()
	cfg := mgr.Config{
		ServiceType: 0x10, // SERVICE_WIN32_OWN_PROCESS
		StartType:   mgr.StartAutomatic,
		DisplayName: svcDisplay,
		Description: svcDesc,
	}
	if s, err := m.OpenService(svcName); err == nil {
		// Already registered: just refresh the binary path + config,
		// so moving the server directory does not break the service.
		defer s.Close()
		if err := s.UpdateConfig(cfg); err != nil {
			return fmt.Errorf("更新已有服务配置失败: %w", err)
		}
		fmt.Printf("服务 %s 已存在，已更新程序路径为 %s\n", svcName, exe)
		return nil
	}
	s, err := m.CreateService(svcName, exe, cfg)
	if err != nil {
		return fmt.Errorf("创建服务失败: %w", err)
	}
	defer s.Close()
	fmt.Printf("服务 %s 已注册（开机自启），程序路径 %s\n", svcName, exe)
	return nil
}

func doUninstall() error {
	m, err := connectMgr()
	if err != nil {
		return err
	}
	defer m.Disconnect()
	s, err := m.OpenService(svcName)
	if err != nil {
		fmt.Printf("服务 %s 未安装，无需卸载。\n", svcName)
		return nil
	}
	defer s.Close()
	_, _ = s.Control(svc.Stop)
	deadline := time.Now().Add(15 * time.Second)
	for time.Now().Before(deadline) {
		st, err := s.Query()
		if err != nil || st.State == svc.Stopped {
			break
		}
		time.Sleep(300 * time.Millisecond)
	}
	if err := s.Delete(); err != nil {
		return fmt.Errorf("删除服务失败: %w", err)
	}
	fmt.Printf("服务 %s 已卸载。\n", svcName)
	return nil
}

func openSvc() (*mgr.Service, error) {
	m, err := connectMgr()
	if err != nil {
		return nil, err
	}
	s, err := m.OpenService(svcName)
	if err != nil {
		m.Disconnect()
		return nil, fmt.Errorf("服务 %s 未安装（先运行 install-service.bat）", svcName)
	}
	// Note: the mgr handle is intentionally left connected; closing
	// the service handle is enough for this short-lived CLI process.
	return s, nil
}

func stateName(st svc.State) string {
	switch st {
	case svc.Stopped:
		return "已停止"
	case svc.StartPending:
		return "正在启动"
	case svc.StopPending:
		return "正在停止"
	case svc.Running:
		return "运行中"
	case svc.ContinuePending:
		return "正在继续"
	case svc.PausePending:
		return "正在暂停"
	case svc.Paused:
		return "已暂停"
	}
	return fmt.Sprintf("未知(%d)", int(st))
}

func waitState(s *mgr.Service, want svc.State, timeout time.Duration) error {
	deadline := time.Now().Add(timeout)
	for time.Now().Before(deadline) {
		st, err := s.Query()
		if err != nil {
			return err
		}
		if st.State == want {
			return nil
		}
		time.Sleep(300 * time.Millisecond)
	}
	st, _ := s.Query()
	return fmt.Errorf("等待超时，当前状态：%s", stateName(st.State))
}

func doStart() error {
	s, err := openSvc()
	if err != nil {
		return err
	}
	defer s.Close()
	st, err := s.Query()
	if err == nil && st.State == svc.Running {
		fmt.Println("服务已经在运行中。")
		return nil
	}
	if err := s.Start(); err != nil {
		return fmt.Errorf("启动失败: %w", err)
	}
	if err := waitState(s, svc.Running, 30*time.Second); err != nil {
		return err
	}
	fmt.Println("服务已启动。")
	return nil
}

func doStop() error {
	s, err := openSvc()
	if err != nil {
		return err
	}
	defer s.Close()
	st, err := s.Query()
	if err == nil && st.State == svc.Stopped {
		fmt.Println("服务已经是停止状态。")
		return nil
	}
	if _, err := s.Control(svc.Stop); err != nil {
		return fmt.Errorf("停止失败: %w", err)
	}
	if err := waitState(s, svc.Stopped, 30*time.Second); err != nil {
		return err
	}
	fmt.Println("服务已停止。")
	return nil
}

func doStatus() error {
	s, err := openSvc()
	if err != nil {
		return err
	}
	defer s.Close()
	st, err := s.Query()
	if err != nil {
		return err
	}
	fmt.Printf("服务 %s 状态：%s\n", svcName, stateName(st.State))
	return nil
}

const usage = `rdsvc — RustDesk Server Pro 的 Windows 服务宿主

用法:
  rdsvc.exe install     注册为 Windows 服务（开机自启，需管理员）
  rdsvc.exe uninstall   停止并卸载服务（需管理员）
  rdsvc.exe start       启动服务
  rdsvc.exe stop        停止服务
  rdsvc.exe restart     重启服务
  rdsvc.exe status      查看服务状态
  （无参数是给 Windows 服务管理器用的，不要直接双击运行）
`

func main() {
	if len(os.Args) < 2 {
		// Launched by SCM — or by a curious double-click, in which
		// case svc.Run errors out and we explain instead of vanishing.
		if err := svc.Run(svcName, rdService{}); err != nil {
			fmt.Println("无法以服务方式运行（本程序应由 Windows 服务管理器启动）。")
			fmt.Println()
			fmt.Print(usage)
			time.Sleep(3 * time.Second)
			os.Exit(1)
		}
		return
	}
	// CLI mode: the messages below are UTF-8 Chinese; switch the
	// console to UTF-8 so they do not turn into mojibake on a GBK
	// (cp936) console. Harmless when output is redirected.
	_ = windows.SetConsoleCP(65001)
	_ = windows.SetConsoleOutputCP(65001)
	var err error
	switch strings.ToLower(os.Args[1]) {
	case "install":
		err = doInstall()
	case "uninstall":
		err = doUninstall()
	case "start":
		err = doStart()
	case "stop":
		err = doStop()
	case "restart":
		if e := doStop(); e != nil {
			err = e
		} else {
			err = doStart()
		}
	case "status":
		err = doStatus()
	default:
		fmt.Print(usage)
		return
	}
	if err != nil {
		fmt.Println("错误：", err)
		os.Exit(1)
	}
}
