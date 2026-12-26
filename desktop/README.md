# 操作秀桌面端（Windows MVP）

操作秀桌面应用以 Windows 优先，架构预留 macOS 适配。第一阶段只验证产品最核心的能力：透明置顶叠加层、鼠标穿透、全局键鼠事件显示，并确保不抢占前台应用的焦点。

## 当前原型
- Tauri 2 桌面壳
- 透明、无边框、置顶窗口
- 启动时开启鼠标事件穿透，点击应落到下方应用
- 使用系统级输入监听接收键盘/鼠标事件并传给叠加层

## 开发环境
- Windows 10/11
- Node.js LTS
- Rust stable
- Microsoft C++ Build Tools / WebView2 Runtime

## 启动
```bash
npm install
npm run tauri dev
```

## 当前边界
这是第一阶段工程骨架，尚未完成安装包、设置界面、皮肤编辑器、OBS 兼容性验证和 macOS 适配。全局输入监听可能受系统权限、安全软件及特定应用限制；后续必须在真实 Windows 环境测试。应用不会模拟或注入输入，只监听并可视化状态。
