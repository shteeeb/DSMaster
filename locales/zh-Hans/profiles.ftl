profiles-title = 配置方案
profiles-subtitle = 切换到游戏窗口时，自动应用该游戏的配置
profiles-auto-switch = 自动切换
profiles-import-dsx = 从 DSX 导入
profiles-new = 新建配置方案

profiles-moved-game = 已将 { $exe } 从“{ $from }”移出
profiles-link-game-prompt = 关联游戏
profiles-clipboard-empty = 剪贴板中没有可导入的文本
profiles-clipboard-invalid = 剪贴板中的文本不是有效的 DSMaster 配置方案 TOML
profiles-imported-default-name = 已导入
profiles-imported-notice = 已导入配置方案“{ $name }”
profiles-dsx-not-installed = 所有 Steam 库中均未安装 DSX
profiles-dsx-none-found = 未找到 DSX 配置方案
profiles-dsx-imported = { $count ->
    [one] 已导入 1 个 DSX 配置方案
   *[other] 已导入 { $count } 个 DSX 配置方案
}
profiles-copied-toml = 已将“{ $name }”复制到剪贴板
profiles-export-failed = 导出失败：{ $err }

profiles-no-games = 无游戏
profiles-games-count = { $count } 个游戏
profiles-default-buttons = 默认按键
profiles-remapped-buttons = { $count ->
    [one] 已重映射 1 个按键
   *[other] 已重映射 { $count } 个按键
}
profiles-summary = { $emu } · { $curve }曲线 · { $remapped }
profiles-active-badge = 当前配置方案
profiles-activate = 启用

profiles-controllers-title = 手柄
profiles-controllers-desc = 已固定的手柄会保留此配置方案，其他手柄仍会随游戏切换。
profiles-unpin-tip = 取消固定以使用当前配置方案
profiles-following-active = 使用当前配置方案
profiles-use-here = 用于此手柄

profiles-games-title = 游戏
profiles-add-game = 添加游戏
profiles-games-desc-on = 切换到其中一个游戏的窗口时，将启用此配置方案。
profiles-games-desc-off = 自动切换已关闭。切换到这些游戏时会继续使用原配置方案。
profiles-games-empty = 尚未关联游戏。
profiles-picker-running = 正在运行
profiles-picker-recent = 最近使用
profiles-picker-empty = 启动一次游戏后，游戏就会显示在这里。
profiles-browse-exe = 浏览并选择游戏的 .exe 文件…

profiles-duplicate = 创建副本
profiles-copy-toml = 复制为 TOML
profiles-reset-settings = 重置设置
profiles-delete-confirm-msg = 删除“{ $name }”？此操作无法撤销。
profiles-delete-confirm-btn = 确认删除

profiles-numbered-name = 配置方案 { $number }
