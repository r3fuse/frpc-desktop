<div align="center">
  <img width="128" height="128" alt="line" src="src/assets/line.png" />
  <h2 align="center">frpc-desktop</h2>
  <p>轻量级Frp跨平台桌面客户端</p>
  <p>可视化配置，轻松地将内网服务穿透到公网</p>
  <br/>
</div>

## 下载

前往 [Releases](https://github.com/r3fuse/frpc-desktop/releases) 下载最新软件包：

| 平台    | 软件包                      |
| ------- | --------------------------- |
| Windows | `.exe` 和 `.msi` 安装包;    |
| Linux   | `.AppImage`, `.deb`, `.rpm` |

## 开发

环境~~要求~~:node v24.22.3、npm 11.19.1、rust工具链(rustc and cargo 1.100.1)
(🤔此环境仅为我开发时环境)

```
npm ci #清除并安装npm依赖
npm run go #Linux平台下以开发模式运行
npm run win #Windows平台下以开发模式运行
npm run tauri build #为当前平台构建安装包
```

## 界面

<img width="1280"  alt="image" src="screenshots/home.png" />
<img width="1280"  alt="image" src="screenshots/proxiesList.png" />
<img width="1280"  alt="image" src="screenshots/frpcSetting.png" />
<img width="1280"  alt="image" src="screenshots/appSetting.png" />
<img width="1280"  alt="image" src="screenshots/about.png" />
