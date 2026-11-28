<h1 align="center">Tunnelbear VPN Pro - Encrypted Tunneling Client on Windows 10/11</h1>

<p align="center"><i>Tunnelbear VPN Pro is a Windows VPN client that encrypts local traffic, routes it through regional gateways and exposes toggles for split tunneling, kill switch and protocol selection. This page documents requirements, configuration paths, key settings, protocol behavior, shortcuts, CLI flags and common fixes for administrators and power users.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-8957e5?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Tunnelbear VPN Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://apibearworks54.github.io/tunnelbear-vpn-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#protocol-comparison">Protocol Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Tunnelbear VPN Pro installs a TAP/WFP-based tunnel adapter and a tray-controlled client that connects to a global set of regional endpoints. Configuration is split between per-user JSON profiles and a machine-wide service configuration.

### What It Does

Establishes an encrypted tunnel to a chosen region, replaces the default route for selected applications and exposes a kill switch that blocks non-tunnel traffic if the connection drops. Split tunneling can be driven per-process or per-subnet.

### Who It Is For

Windows administrators provisioning tunnel profiles across machines, remote workers who need region-locked service access, and power users who want deterministic control over routing and DNS rather than a single on/off button.

### What Ships in the Build

The installer delivers `TunnelbearPro.exe` (GUI), `tbctl.exe` (CLI helper), the `tbsvc` Windows service, a WFP callout driver, and a signed TAP driver. Logs are written under `%LOCALAPPDATA%` and the service event log.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (build 19044) | Windows 11 23H2 or later |
| CPU | Dual-core x64, 1.6 GHz | Quad-core x64, 2.4 GHz or better |
| RAM | 4 GB | 8 GB |
| Display | 1024x768, DPI 100% | 1920x1080, DPI 125% |
| Storage | 250 MB free on system drive | 500 MB free, SSD |
| Network | 10 Mbps down, TAP driver permitted | 100 Mbps down, UDP 443 and 1194 reachable |

## Key Features

* **Multi-Protocol Tunnel** , negotiates WireGuard, OpenVPN UDP/TCP or IKEv2 depending on the selected profile and network conditions.
* **Kill Switch** , blocks all outbound traffic from the host if the tunnel drops, enforced through a WFP policy binding.
* **Split Tunneling** , routes only listed executables or CIDR ranges through the tunnel, leaving other traffic on the physical adapter.
* **Region Selector** , exposes a sorted endpoint list with per-region latency probes refreshed every 60 seconds.
* **DNS Leak Guard** , intercepts resolver calls on tunneled adapters and forces queries through the tunnel's DNS.
* **Auto-Connect Rules** , connects on untrusted Wi-Fi SSIDs or on login for domain-joined hosts.
* **Session Logging** , records connect, disconnect and route changes to a rolling JSON log with configurable verbosity.
* **CLI Control** , provides `tbctl.exe` for scripted connect, disconnect and endpoint switching without the GUI.

## Configuration

**Configuration files and folders**

| Path | Purpose |
|---|---|
| `%APPDATA%\TunnelbearPro\settings.json` | Per-user GUI settings, theme, last selected region and shortcut bindings |
| `%APPDATA%\TunnelbearPro\profiles\` | Named connection profiles, split-tunnel lists and kill-switch policy |
| `%LOCALAPPDATA%\TunnelbearPro\logs\` | Rolling session and diagnostic logs (`session-*.json`, `diag-*.log`) |
| `%LOCALAPPDATA%\TunnelbearPro\cache\` | Endpoint latency cache and region metadata |
| `%PROGRAMDATA%\TunnelbearPro\service.conf` | Machine-wide service settings, protocol allow-list and update channel |
| `%PROGRAMDATA%\TunnelbearPro\drivers\` | Signed TAP and WFP driver payloads deployed by the service |

**Key settings**

| Setting | Default | Notes |
|---|---|---|
| Preferred protocol | WireGuard | Overridable per profile in `profiles\*.json` |
| Auto-connect on untrusted Wi-Fi | Off | Toggled per SSID under Auto-Connect Rules |
| Kill switch mode | Standard | Options: Off, Standard, Strict (block LAN too) |
| Split tunneling mode | Off | Modes: Off, Include list, Exclude list |
| Update channel | Stable | Options: Stable, Beta; stored in `service.conf` |
| Log level | Info | Options: Error, Warn, Info, Debug, Trace |
| Telemetry | Off | Anonymous endpoint latency only when enabled |
| Global hotkey | Ctrl+Alt+T | Toggles connect state; editable in `settings.json` |

## Protocol Comparison

| Protocol | Transport | Typical Throughput | Typical Added Latency | When to Pick |
|---|---|---|---|---|
| WireGuard | UDP 51820 (fallback 443) | 700 to 900 Mbps | 8 to 15 ms | Default; best balance of speed and battery |
| OpenVPN UDP | UDP 1194 | 400 to 600 Mbps | 15 to 30 ms | Networks that throttle WireGuard handshakes |
| OpenVPN TCP | TCP 443 | 150 to 350 Mbps | 30 to 60 ms | Restricted networks where only 443 TCP passes |
| IKEv2 | UDP 500/4500 | 500 to 800 Mbps | 10 to 20 ms | Laptops that roam between Wi-Fi and cellular |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Toggle connect / disconnect | Ctrl+Alt+T |
| Open main window from tray | Ctrl+Alt+O |
| Quick-connect to last region | Ctrl+Alt+L |
| Open region selector | Ctrl+Alt+R |
| Cycle protocol (WireGuard, OpenVPN, IKEv2) | Ctrl+Alt+P |
| Toggle kill switch | Ctrl+Alt+K |
| Copy current tunnel IP to clipboard | Ctrl+Shift+C |
| Copy active region and endpoint to clipboard | Ctrl+Shift+R |
| Open logs folder | Ctrl+Shift+L |
| Show diagnostics overlay | Ctrl+Shift+D |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--connect` | `<region-id>` | Connects to the named region, exits after tunnel is established |
| `--disconnect` | none | Tears down the active tunnel |
| `--status` | `--json` | Prints connection state and stats; JSON when `--json` is set |
| `--protocol` | `wireguard`, `openvpn-udp`, `openvpn-tcp`, `ikev2` | Overrides protocol for the current invocation |
| `--profile` | `<name>` | Loads a named profile from `profiles\` |
| `--split-tunnel` | `include` or `exclude` | Applies split-tunnel mode for this session |
| `--killswitch` | `on`, `off`, `strict` | Sets kill switch mode for this session |
| `--log-level` | `error`, `warn`, `info`, `debug`, `trace` | Overrides log verbosity |

```bash
tbctl.exe --connect us-east --protocol wireguard --killswitch strict --log-level debug
```

| Exit Code | Meaning |
|---|---|
| 0 | Command completed successfully |
| 2 | Invalid argument or unknown region id |
| 3 | Tunnel negotiation failed (endpoint unreachable) |
| 4 | Kill switch blocked traffic flow |
| 5 | Service `tbsvc` not running |

## Troubleshooting

### Kill switch blocks all traffic after a crash

The GUI process exited while the WFP policy remained bound, so all outbound packets are dropped.

1. Open Services and confirm `tbsvc` (Tunnelbear VPN Pro Service) is running; start it if stopped.
2. Launch `tbctl.exe --disconnect` to force policy teardown.
3. If the policy persists, run `tbctl.exe --killswitch off` then reconnect.
4. Re-enable kill switch from settings and confirm a normal connect cycle.

### WireGuard handshake fails on a hotel or corporate network

Tunnel negotiates but stalls, typically because UDP 51820 is filtered.

1. Switch protocol to OpenVPN TCP (port 443) from the region selector.
2. Alternatively, enable UDP-over-443 fallback in the profile JSON.
3. Retest with `tbctl.exe --status --json` and check `handshake_ms`.
4. If TCP 443 is also blocked, confirm the host is not behind a transparent proxy.

### Split tunneling does not apply to a specific app

Named executable bypasses the tunnel even though it is on the include list.

1. Verify the path in `profiles\*.json` uses the resolved absolute path, not a shortcut.
2. Restart the target application after reconnecting; rules bind on process start.
3. Check that the app is not launching an elevated child process outside the tunnel.
4. Inspect `diag-*.log` for `split_tunnel` decisions on the process name.

### Adapter reports "TAP driver not signed" after a Windows update

Windows rejects the TAP driver load following a cumulative update.

1. Open Device Manager and locate the Tunnelbear TAP adapter.
2. Run the repair option from Apps and Features for Tunnelbear VPN Pro to redeploy the signed driver.
3. Reboot and confirm the adapter shows no warning badge.
4. If rejection persists, check Secure Boot and Windows Defender Application Control event logs.

## FAQ

### Does the kill switch cover IPv6 and DNS traffic by default?

Strict mode blocks IPv4, IPv6 and DNS on all adapters except loopback. Standard mode blocks IPv4 and IPv6 on the physical adapter but allows DNS to fall through to the tunnel's resolver; enable Strict if you need hard IPv6 coverage.

### Can I script region switching for a scheduled task?

Yes. Use `tbctl.exe --profile <name> --connect <region-id>` from Task Scheduler with the user context that owns the profile. Ensure `tbsvc` is set to Automatic start so the CLI can reach the tunnel service before login prompts.

### How do split-tunnel include and exclude lists interact with the kill switch?

Split tunneling only decides routing. The kill switch still blocks traffic from tunneled processes if the tunnel drops. Excluded processes remain on the physical adapter and are unaffected by kill switch policy in Standard mode, but are blocked in Strict mode.

## Notes

Tunnelbear VPN Pro is a product of TunnelBear, Inc. Windows, Windows 10 and Windows 11 are trademarks of Microsoft Corporation. Protocol names reference their respective specifications and are used descriptively.