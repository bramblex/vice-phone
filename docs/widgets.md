# Desktop widgets · 桌面小组件

## English

In `app.json`, add `"widget": { "columns": 2 }` for a half row or use `4` for a full row. Omit the field for a standard icon. Each widget replaces its own icon. The host displays the app icon, name and a single line of plain text. Confirm opens the app. The host keeps app order and starts a new row when the next widget does not fit.

Web apps can call `window.larpPhoneApp.setWidget("2 / 5 done")`. Native apps can check for `widget_v1` in Welcome and send the following message through their own control channel.

```json
{"type":"widget","text":"2 / 5 done"}
```

The host uses the sender's identity. It accepts up to 96 characters and clips long lines to the available width. Send an empty string to restore the app subtitle. Publish on initial load and when the value changes. Updates are held in memory and do not start a background process. Use a summary suitable for display on the home screen.

## 简体中文

在 `app.json` 中加入 `"widget": { "columns": 2 }` 可占半行，填 `4` 占一整行。省略时显示普通图标。组件替代自己的应用图标，显示应用标志、名称和一行纯文本，按确认打开应用。宿主保留应用排序，当前行剩余位置不够时，整个组件换到下一行。

Web 应用调用 `window.larpPhoneApp.setWidget("已完成 2 / 5 项")`。原生应用可检查 Welcome 中的 `widget_v1`，再通过自己的控制通道发送以下消息。

```json
{"type":"widget","text":"已完成 2 / 5 项"}
```

宿主按发送方确定组件归属，最多保留 96 个字符，超出宽度的文字显示省略号。发送空字符串恢复应用副标题。请在首次加载和数据变化时更新。状态仅保存在内存中，不额外启动后台进程。建议只展示适合出现在桌面的摘要。

[Static Notes · 备忘录示例](../examples/static-notes/www/index.html)
