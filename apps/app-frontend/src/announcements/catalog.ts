export type AnnouncementLocale = 'en-US' | 'zh-CN'

export type AnnouncementChangeType =
    'added' | 'changed' | 'deprecated' | 'removed' | 'fixed' | 'security'

export type LocalizedAnnouncementText = Readonly<Record<AnnouncementLocale, string>>

export type AnnouncementChange = LocalizedAnnouncementText

export type LauncherAnnouncement = {
    readonly id: string
    readonly version: string
    readonly publishedAt: string
    readonly title: LocalizedAnnouncementText
    readonly changes: Readonly<
        Partial<Record<AnnouncementChangeType, readonly AnnouncementChange[]>>
    >
    readonly notes?: LocalizedAnnouncementText
    readonly externalUrl?: string
}

export const ANNOUNCEMENT_CHANGE_TYPES: readonly AnnouncementChangeType[] = [
    'added',
    'changed',
    'deprecated',
    'removed',
    'fixed',
    'security',
]

export const launcherAnnouncements: readonly LauncherAnnouncement[] = [
    {
        id: 'launcher-1.11.6',
        version: '1.11.6',
        publishedAt: '2026-12-18',
        title: {
            'en-US': 'Axolotl Launcher 1.11.6',
            'zh-CN': 'Axolotl Launcher 1.11.6',
        },
        changes: {
            added: [
                {
                    'en-US': 'Added an Easter egg to Discover.',
                    'zh-CN': '在「发现」页面藏了一个彩蛋。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Windows uninstallation can now continue with remaining app data intact if cleanup fails, or retry after the blocked file is released.',
                    'zh-CN':
                        'Windows 卸载时若应用数据清理失败，可以保留剩余数据并继续卸载，或解除文件占用后重试。',
                },
                {
                    'en-US':
                        'Improved responsiveness when copying instances with many small files.',
                    'zh-CN': '复制包含大量小文件的实例时，启动器响应更流畅。',
                },
                {
                    'en-US':
                        'The launcher now periodically removes obsolete data left behind by pack syncing.',
                    'zh-CN': '启动器会定期清理同步资源包和数据包留下的废弃数据。',
                },
            ],
            fixed: [
                {
                    'en-US': 'Fixed stalled downloads that could hang indefinitely during a retry.',
                    'zh-CN': '修复部分下载停滞后，重试时一直卡住的问题。',
                },
                {
                    'en-US': 'Fixed some CurseForge downloads failing after a redirect.',
                    'zh-CN': '修复部分 CurseForge 文件在重定向后下载失败的问题。',
                },
                {
                    'en-US':
                        'Fixed game setup failing to download the Minecraft logging configuration when one Mojang download host was unavailable.',
                    'zh-CN':
                        '修复 Mojang 的一个下载站点不可用时，游戏安装无法下载 Minecraft 日志配置的问题。',
                },
                {
                    'en-US': 'Fixed some OptiFine installers failing to download.',
                    'zh-CN': '修复部分 OptiFine 安装器下载失败的问题。',
                },
                {
                    'en-US':
                        'Fixed active download progress disappearing from the title bar when other jobs entered the queue.',
                    'zh-CN': '修复其他任务加入队列后，标题栏不再显示正在进行的下载进度的问题。',
                },
                {
                    'en-US':
                        'Fixed earlier launcher versions rejecting some Windows portable updates.',
                    'zh-CN': '修复较早版本的启动器无法安装部分 Windows 便携版更新的问题。',
                },
                {
                    'en-US':
                        'Fixed instance removal failing when portable task history was missing.',
                    'zh-CN': '修复便携版任务记录缺失时无法移除实例的问题。',
                },
                {
                    'en-US':
                        'Fixed the high-performance GPU preference for Minecraft also affecting the launcher on Windows.',
                    'zh-CN':
                        '修复 Windows 下为 Minecraft 启用高性能 GPU 后，启动器也受到影响的问题。',
                },
                {
                    'en-US':
                        'Fixed memory cleanup interfering with reopening the launcher on Windows.',
                    'zh-CN': '修复 Windows 下内存清理可能干扰启动器窗口恢复的问题。',
                },
                {
                    'en-US':
                        'Fixed maximizing the game window and applying a custom title for Minecraft versions that use SDL on Windows.',
                    'zh-CN':
                        '修复 Windows 下使用 SDL 的 Minecraft 版本无法自动最大化游戏窗口或应用自定义标题的问题。',
                },
                {
                    'en-US':
                        'Fixed notifications failing to reappear when the same action was repeated.',
                    'zh-CN': '修复重复执行同一操作时通知不再出现的问题。',
                },
                {
                    'en-US':
                        'Fixed sharing messages for copied text, links, and QR codes appearing in the wrong language.',
                    'zh-CN': '修复分享时复制文本、链接和二维码的提示语言不正确的问题。',
                },
                {
                    'en-US':
                        'Fixed outlines being clipped at the edges of the Home calendar widget.',
                    'zh-CN': '修复首页日历组件边缘的选中、悬停和焦点描边被裁切的问题。',
                },
                {
                    'en-US':
                        'Fixed the account selection badge being hidden by moving cards during first-run setup.',
                    'zh-CN': '修复首次设置时，账号选中标记被移动中的卡片遮挡的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.11.5',
        version: '1.11.5',
        publishedAt: '2026-12-13',
        title: {
            'en-US': 'Axolotl Launcher 1.11.5',
            'zh-CN': 'Axolotl Launcher 1.11.5',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'You can now remove an instance whose folder is missing and export its retained backups from Storage & backups.',
                    'zh-CN':
                        '现在可以移除文件夹已不存在的实例，并在「存储与备份」中导出保留的备份。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'When importing multiple instances from Modrinth, you can retry or skip a failed scan and continue without a download size estimate.',
                    'zh-CN':
                        '从 Modrinth 批量导入实例时，可以单独重试或跳过扫描失败的实例，无法估算下载量时也能继续导入。',
                },
                {
                    'en-US':
                        'Forced multi-connection downloads now apply only to eligible large files in batches of modpack mods or Minecraft assets.',
                    'zh-CN':
                        '强制多连接下载现在只用于批量下载整合包模组或 Minecraft 资源时符合条件的大文件。',
                },
                {
                    'en-US':
                        'When mirrors are disabled, the launcher now explains that OptiFine downloads require BMCLAPI.',
                    'zh-CN': '禁用镜像时，启动器会提示下载 OptiFine 需要使用 BMCLAPI 镜像。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed the launcher showing a saved Java installation as usable even when it could not start.',
                    'zh-CN': '修复已配置的 Java 无法启动却仍显示为可用的问题。',
                },
                {
                    'en-US':
                        'Fixed Minecraft launching again when the launcher window reopened after a game started from a shortcut had closed.',
                    'zh-CN':
                        '修复通过快捷方式启动游戏后，退出游戏并恢复启动器窗口时游戏再次启动的问题。',
                },
                {
                    'en-US':
                        'Fixed cache cleanup failing on Windows when two paths referred to the same database.',
                    'zh-CN': '修复 Windows 下同一数据库的路径写法不同时缓存清理失败的问题。',
                },
                {
                    'en-US':
                        'Fixed misplaced window controls during setup on macOS and missing controls in full screen.',
                    'zh-CN': '修复 macOS 初始设置时窗口按钮错位以及全屏时按钮消失的问题。',
                },
                {
                    'en-US':
                        'Fixed the launcher font failing to load after a redirect from Modrinth.',
                    'zh-CN': '修复 Modrinth 重定向字体请求后启动器字体加载失败的问题。',
                },
                {
                    'en-US':
                        'Fixed LogShare version details overlapping the export buttons in short windows.',
                    'zh-CN': '修复窗口高度较小时 LogShare 版本信息与导出按钮重叠的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.11.4',
        version: '1.11.4',
        publishedAt: '2026-12-06',
        title: {
            'en-US': 'Axolotl Launcher 1.11.4',
            'zh-CN': 'Axolotl Launcher 1.11.4',
        },
        changes: {
            changed: [
                {
                    'en-US':
                        'Improved content toggles by updating the content list without triggering a full rescan.',
                    'zh-CN': '优化内容启用与禁用操作，无需重新扫描整个内容列表即可更新状态。',
                },
                {
                    'en-US':
                        'Improved metadata downloads by allowing eligible fallback sources to respond in parallel.',
                    'zh-CN': '优化元数据下载，允许符合条件的备用来源并行响应。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed CurseForge modpack updates publishing the target version before its content and loader installation had completed.',
                    'zh-CN':
                        '修复 CurseForge 整合包更新时，目标版本的内容和加载器尚未安装完成就提前显示为已更新的问题。',
                },
                {
                    'en-US': 'Fixed installation reviews being blocked while the game was running.',
                    'zh-CN': '修复游戏运行期间无法查看内容安装预览的问题。',
                },
                {
                    'en-US':
                        'Fixed hiding installed projects on Discover when the same project was available from another content source.',
                    'zh-CN': '修复发现页面隐藏已安装项目时，未正确排除其他内容源中同一项目的问题。',
                },
                {
                    'en-US':
                        'Fixed the server launch split button not appearing on the instance page.',
                    'zh-CN': '修复实例页面未显示服务器启动分栏按钮的问题。',
                },
                {
                    'en-US':
                        'Fixed launcher message catalog inconsistencies in English and Chinese.',
                    'zh-CN': '修复启动器英文和中文语言目录中的文案不一致问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.11.3',
        version: '1.11.3',
        publishedAt: '2026-12-02',
        title: {
            'en-US': 'Axolotl Launcher 1.11.3',
            'zh-CN': 'Axolotl Launcher 1.11.3',
        },
        changes: {
            added: [
                {
                    'en-US': 'Added support for custom relay addresses in RedStone Online 2.1.',
                    'zh-CN': 'RedStone Online 2.1 新增自定义中继地址支持。',
                },
                {
                    'en-US':
                        'Added a way to review and dismiss unavailable recovery history from storage settings.',
                    'zh-CN': '存储设置新增查看和清除不可用恢复历史提示的功能。',
                },
            ],
            changed: [
                {
                    'en-US': 'Updated the multiplayer integration to RedStone Online 2.1.',
                    'zh-CN': '将联机集成更新至 RedStone Online 2.1。',
                },
                {
                    'en-US':
                        'Improved storage analysis with progress reporting and cancellation during metadata analysis.',
                    'zh-CN': '优化存储分析，读取文件信息时也会显示进度并支持取消。',
                },
                {
                    'en-US':
                        'Improved content update checks by reusing cached results after unrelated instance edits.',
                    'zh-CN': '优化内容更新检查，在实例发生无关修改后复用已有检查结果。',
                },
                {
                    'en-US':
                        'Improved launcher shutdown responsiveness by moving ordinary shutdown work off the interface thread.',
                    'zh-CN': '优化启动器退出响应，将常规退出工作移至界面线程之外。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed recovery history paths becoming unusable after launcher data was moved or copied.',
                    'zh-CN': '修复移动或复制启动器数据后，恢复历史路径无法使用的问题。',
                },
                {
                    'en-US':
                        'Fixed missing or unreadable recovery history not being clearly reported in storage settings.',
                    'zh-CN': '修复恢复历史缺失或无法读取时，存储设置中提示不明确的问题。',
                },
                {
                    'en-US': 'Fixed stale managed instance profiles not being removed safely.',
                    'zh-CN': '修复无法安全移除过期托管实例配置的问题。',
                },
                {
                    'en-US':
                        'Fixed linked PCL instances not rediscovering their version manifests after the version directory moved.',
                    'zh-CN': '修复关联的 PCL 实例在版本目录移动后，无法重新找到版本配置的问题。',
                },
                {
                    'en-US':
                        'Fixed world datapacks becoming unavailable for deletion while content scans were running.',
                    'zh-CN': '修复内容扫描期间无法删除世界数据包的问题。',
                },
                {
                    'en-US':
                        'Fixed the alpha update channel being rejected when processing instance settings.',
                    'zh-CN': '修复处理实例设置时拒绝 alpha 更新通道的问题。',
                },
                {
                    'en-US':
                        'Fixed the back-to-top button overlapping pagination controls on browse pages.',
                    'zh-CN': '修复浏览页面的返回顶部按钮遮挡分页控件的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.11.2',
        version: '1.11.2',
        publishedAt: '2026-11-28',
        title: {
            'en-US': 'Axolotl Launcher 1.11.2',
            'zh-CN': 'Axolotl Launcher 1.11.2',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added file associations for .litematic, .schem, and .schematic files, with options to open them in Schematic Workshop.',
                    'zh-CN':
                        '新增 .litematic、.schem 和 .schematic 文件关联，支持使用投影工坊打开这些文件。',
                },
                {
                    'en-US': 'Added document icons for modpack and schematic files.',
                    'zh-CN': '新增整合包和投影文件的文档图标。',
                },
                {
                    'en-US':
                        'Added a page-size selector to Favorites and remembered the selected size.',
                    'zh-CN': '收藏页面新增每页数量选择，并记住所选设置。',
                },
                {
                    'en-US':
                        'Added a local, read-only observability MCP for inspecting recent diagnostic events, metrics, and spans.',
                    'zh-CN':
                        '新增本地只读可观测性 MCP，可供 AI 客户端查看近期诊断事件、指标和执行记录。',
                },
                {
                    'en-US': 'Added CurseForge CDN fallback addresses to generic modpack exports.',
                    'zh-CN': '通用整合包导出新增 CurseForge CDN 备用下载地址。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Reworked launcher data storage to separate persistent data from rebuildable caches.',
                    'zh-CN': '调整启动器数据存储，将需要持久保留的数据与可重新生成的缓存分离。',
                },
                {
                    'en-US':
                        'Improved instance synchronization by avoiding redundant snapshots and reclaiming old snapshots after startup.',
                    'zh-CN': '优化实例同步，减少重复快照，并在启动后清理旧快照。',
                },
                {
                    'en-US':
                        'Improved storage analysis with per-entry progress, cancellation, and faster metadata reads.',
                    'zh-CN': '优化存储分析，显示逐项扫描进度、支持取消，并减少文件信息读取耗时。',
                },
                {
                    'en-US':
                        'Improved launcher update downloads by testing distribution nodes, retrying another node, and falling back to signed GitHub Releases artifacts.',
                    'zh-CN':
                        '优化启动器更新下载，支持测试和切换分发节点，并回退到带签名校验的 GitHub Releases 更新包。',
                },
                {
                    'en-US':
                        'Improved instance navigation by reusing detail snapshots and reducing repeated library refreshes.',
                    'zh-CN': '优化实例页面切换，复用实例详情快照并减少实例库重复刷新。',
                },
                {
                    'en-US':
                        'Improved installation feedback by identifying tasks that block changes to an instance.',
                    'zh-CN': '优化安装提示，显示阻止实例修改的具体任务。',
                },
                {
                    'en-US':
                        'Improved tooltip positioning when controls move, resize, or scroll out of view.',
                    'zh-CN': '优化控件移动、缩放或滚出视野时的提示位置与显示行为。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed linked PCL CE instances failing to launch because of version arguments, libraries, or runtime dependency selection.',
                    'zh-CN':
                        '修复关联的 PCL CE 实例因版本参数、库文件或运行时依赖选择而无法启动的问题。',
                },
                {
                    'en-US':
                        'Fixed linked Minecraft instances losing their configured paths when directories were moved or accessed through junctions.',
                    'zh-CN':
                        '修复关联的 Minecraft 目录被移动或通过目录联接访问时，实例丢失配置路径的问题。',
                },
                {
                    'en-US':
                        'Fixed importing unmanaged instances from an older Axolotl data directory.',
                    'zh-CN': '修复从旧 Axolotl 数据目录导入非托管实例的问题。',
                },
                {
                    'en-US': 'Fixed the Home page failing to load while offline.',
                    'zh-CN': '修复断网时主页无法加载的问题。',
                },
                {
                    'en-US':
                        'Fixed Windows launcher windows reopening outside the reachable screen area.',
                    'zh-CN': '修复 Windows 启动器窗口重新打开时出现在屏幕可访问区域之外的问题。',
                },
                {
                    'en-US':
                        'Fixed a blank window flashing during Windows startup and added retry guidance for startup failures.',
                    'zh-CN':
                        '修复 Windows 启动时短暂闪出空白窗口的问题，并为启动失败提供重试提示。',
                },
                {
                    'en-US':
                        'Fixed a game process no longer being tracked when the process detector stopped.',
                    'zh-CN': '修复进程检测器停止后，启动器不再跟踪已运行游戏的问题。',
                },
                {
                    'en-US':
                        'Fixed FreeType repair failures or timeouts blocking Minecraft from launching.',
                    'zh-CN': '修复 FreeType 修复失败或超时阻止 Minecraft 启动的问题。',
                },
                {
                    'en-US':
                        'Fixed a launcher-managed Java runtime not being removed correctly from settings.',
                    'zh-CN': '修复无法在设置中正确卸载启动器管理的 Java 运行环境的问题。',
                },
                {
                    'en-US':
                        'Fixed loader version catalogs ignoring the configured metadata mirror settings.',
                    'zh-CN': '修复加载器版本列表未遵循元数据镜像设置的问题。',
                },
                {
                    'en-US':
                        'Fixed NeoForge downloads and server libraries lacking configured or ForgeCDN fallback routes.',
                    'zh-CN':
                        '修复 NeoForge 下载和服务器库文件未使用已配置镜像或 ForgeCDN 备用地址的问题。',
                },
                {
                    'en-US':
                        'Fixed automatic batch installations not honoring explicitly required dependency versions.',
                    'zh-CN': '修复自动批量安装未遵循明确指定的依赖版本的问题。',
                },
                {
                    'en-US':
                        'Fixed installing mods with declared incompatibilities being blocked by dependency resolution.',
                    'zh-CN': '修复安装声明了不兼容关系的模组时，被依赖分析阻止的问题。',
                },
                {
                    'en-US':
                        'Fixed room status not refreshing when no local network ports had been detected.',
                    'zh-CN': '修复尚未检测到局域网端口时，联机房间状态不刷新的问题。',
                },
                {
                    'en-US':
                        "Fixed Terracotta failing to start on Windows or join a room when the guest address omitted Minecraft's default port.",
                    'zh-CN':
                        '修复 Windows 上 Terracotta 启动失败，以及客户端地址省略 Minecraft 默认端口时无法加入房间的问题。',
                },
                {
                    'en-US':
                        'Fixed Discover search becoming uneditable while filters were loading and carrying an unfinished query into another browse context.',
                    'zh-CN':
                        '修复发现页面加载筛选条件时无法编辑搜索，以及未提交的搜索内容被带入其他浏览上下文的问题。',
                },
                {
                    'en-US':
                        'Fixed installed badges disappearing when clearing the selection on the Favorites page.',
                    'zh-CN': '修复在收藏页面清除选择时，已安装标记消失的问题。',
                },
                {
                    'en-US':
                        'Fixed the modpack update dialog showing the wrong installed release after applying pack overrides.',
                    'zh-CN': '修复应用整合包覆盖文件后，更新界面显示错误的已安装版本的问题。',
                },
                {
                    'en-US':
                        'Fixed dragged modpack files not showing a preview of the selected archive.',
                    'zh-CN': '修复拖入整合包文件时，未预览所选压缩包的问题。',
                },
                {
                    'en-US': 'Fixed instance log processing stalling after leaving the Logs tab.',
                    'zh-CN': '修复离开日志页面后，实例日志处理可能卡住的问题。',
                },
                {
                    'en-US':
                        'Fixed data migration failing when the destination directory had not yet been prepared and omitting skipped folders from its report.',
                    'zh-CN':
                        '修复数据迁移目标目录尚未准备好时迁移失败，以及迁移报告未列出跳过文件夹的问题。',
                },
                {
                    'en-US':
                        'Fixed verified recovery history not reconnecting after launcher data was copied.',
                    'zh-CN': '修复复制启动器数据后，已校验的恢复历史未重新关联的问题。',
                },
                {
                    'en-US':
                        'Fixed external accounts with missing client tokens not prompting for sign-in.',
                    'zh-CN': '修复外部账号缺少客户端令牌时未提示重新登录的问题。',
                },
                {
                    'en-US':
                        'Fixed translation requests repeatedly retrying rejected DeepL credentials.',
                    'zh-CN': '修复 DeepL 凭据被拒绝后，翻译请求仍反复重试的问题。',
                },
                {
                    'en-US':
                        'Fixed launcher exit deadlines depending on an unresponsive asynchronous runtime.',
                    'zh-CN': '修复异步运行时无响应时，启动器退出超时无法生效的问题。',
                },
            ],
            security: [
                {
                    'en-US':
                        'Updated the FreeType library used by Minecraft 26.3 and later, with verified repairs saved before launch.',
                    'zh-CN':
                        '更新 Minecraft 26.3 及以上版本使用的 FreeType 库，并在启动前保存已校验的修复结果。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.11.1',
        version: '1.11.1',
        publishedAt: '2026-11-18',
        title: {
            'en-US': 'Axolotl Launcher 1.11.1',
            'zh-CN': 'Axolotl Launcher 1.11.1',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added Theme Suite for importing and applying theme packs with custom colours, styles, and pages.',
                    'zh-CN': '新增主题套件，支持导入和应用包含自定义颜色、样式和页面的主题包。',
                },
                {
                    'en-US':
                        'Added custom background, surface, and text colour controls, plus appearance snapshot export.',
                    'zh-CN': '新增自定义背景、表面和文字颜色设置，以及外观快照导出。',
                },
                {
                    'en-US':
                        'Added first and last page controls and a page-jump input to pagination bars.',
                    'zh-CN': '分页栏新增首页、末页按钮和页码跳转输入框。',
                },
                {
                    'en-US':
                        'Added a disconnected indicator in the bottom-right corner with a connection status tooltip.',
                    'zh-CN': '新增窗口右下角断网状态提示，悬浮时显示连接状态。',
                },
                {
                    'en-US':
                        'Added a button to open Windows network settings from the offline page.',
                    'zh-CN': 'Windows 版断网页面新增一键打开系统网络设置的按钮。',
                },
                {
                    'en-US': 'Added a Discord invite link to About > Project & community.',
                    'zh-CN': '关于页的“项目与社区”新增 Discord 社区邀请入口。',
                },
                {
                    'en-US':
                        'Added hover expansion for pinned instance directory badges on Home, revealing full paths with smooth scrolling and three-second pauses.',
                    'zh-CN': '主页固定实例的目录标签新增悬停展开，支持完整路径缓动滚动和三秒停留。',
                },
                {
                    'en-US':
                        'Added smooth looping for overflowing Home card details, with faded edges and three-second pauses at the beginning.',
                    'zh-CN':
                        '主页卡片的超长说明新增缓动循环滚动和两侧渐隐，每轮在文字开头停留三秒。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Improved accessibility with clearer labels for icon-only controls, notification announcements, and more consistent dialog focus.',
                    'zh-CN': '优化无障碍体验，为纯图标控件补充标签，改进通知播报和对话框焦点处理。',
                },
                {
                    'en-US':
                        'Improved narrow-window layouts with responsive pagination and scrollable content.',
                    'zh-CN': '优化窄窗口布局，改善分页栏和页面滚动表现。',
                },
                {
                    'en-US': 'Improved project translation by batching Bili Index requests.',
                    'zh-CN': '优化项目翻译，批量处理 Bili Index 翻译请求。',
                },
                {
                    'en-US':
                        'Improved Windows installation by detecting outdated WebView2 runtimes and providing update guidance.',
                    'zh-CN': '优化 Windows 安装流程，检测过旧的 WebView2 运行时并提供更新指引。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed offline navigation to Discover, Favorites, project details, and instance creation, with connection guidance and retry controls.',
                    'zh-CN':
                        '修复断网时无法进入浏览、收藏、项目详情和创建实例页面的问题，并显示网络检查提示和重试按钮。',
                },
                {
                    'en-US':
                        'Fixed the missing Data Packs category in Discover for Minecraft 26.x instances, including vanilla instances.',
                    'zh-CN':
                        '修复 Minecraft 26.x 实例（包括原版实例）在发现页缺少“数据包”分类的问题。',
                },
                {
                    'en-US':
                        'Fixed newer NeoForge instances failing to launch from external game directories with an installation corruption error.',
                    'zh-CN': '修复新版 NeoForge 实例使用外部游戏目录时，启动报安装损坏错误的问题。',
                },
                {
                    'en-US':
                        'Fixed Home incorrectly showing worlds as in use and disabling their play buttons when no game was running.',
                    'zh-CN': '修复未运行游戏时，主页误报世界正在使用中并禁用启动按钮的问题。',
                },
                {
                    'en-US':
                        'Fixed missing or unavailable instances blocking Home or leaving the launcher on an invalid instance page.',
                    'zh-CN': '修复实例缺失或不可用时阻塞主页，或使启动器停留在无效实例页面的问题。',
                },
                {
                    'en-US':
                        'Fixed launcher upgrades selecting the wrong database channel and preventing Home from loading across channels.',
                    'zh-CN':
                        '修复启动器升级时数据库通道选择错误，以及跨通道实例选择阻塞主页加载的问题。',
                },
                {
                    'en-US':
                        'Fixed cape previews failing to load because of WebView cross-origin restrictions.',
                    'zh-CN': '修复披风预览受 WebView 跨域限制而无法加载的问题。',
                },
                {
                    'en-US':
                        'Fixed automatic garbage collector selection when launching Minecraft from the system tray.',
                    'zh-CN': '修复从系统托盘启动 Minecraft 时自动垃圾回收器选择异常的问题。',
                },
                {
                    'en-US':
                        'Fixed Minecraft 26.3 authentication when using the Fallen authentication proxy.',
                    'zh-CN': '修复使用 Fallen 验证代理时 Minecraft 26.3 的验证问题。',
                },
                {
                    'en-US':
                        'Fixed malformed Modrinth project identities preventing other installed content from being checked for updates.',
                    'zh-CN': '修复无效 Modrinth 项目标识阻塞其他已安装内容更新检查的问题。',
                },
                {
                    'en-US':
                        'Fixed dependency refresh not using the current resource service and allowed cleanup of missing resource backups.',
                    'zh-CN': '修复依赖刷新未使用当前资源服务的问题，并允许清理已缺失的资源备份。',
                },
                {
                    'en-US':
                        'Fixed MRPack installation failing to stage overrides with long paths.',
                    'zh-CN': '修复 MRPack 安装时无法暂存长路径覆盖文件的问题。',
                },
                {
                    'en-US':
                        'Fixed browser form history suggestions appearing in the command generator\'s "Command to run" field after restarting the launcher.',
                    'zh-CN': '修复重启启动器后，指令生成器弹出浏览器表单历史建议的问题。',
                },
                {
                    'en-US': 'Fixed sidebar icons being draggable as links or images.',
                    'zh-CN': '修复侧边栏图标可被拖出为链接或图片的问题。',
                },
                {
                    'en-US':
                        'Fixed localized system font family names not being displayed in font selection.',
                    'zh-CN': '修复字体选择中未显示系统字体的本地化名称的问题。',
                },
                {
                    'en-US': 'Fixed compact project card actions covering the download count.',
                    'zh-CN': '修复紧凑项目卡片的操作按钮遮挡下载量的问题。',
                },
            ],
            security: [
                {
                    'en-US':
                        'Added permission checks and isolation for theme pack pages, storage, and network access.',
                    'zh-CN': '为主题包页面、存储和网络访问加入权限检查与隔离。',
                },
                {
                    'en-US':
                        'Fixed MRPack overrides with paths that differ only by letter case being applied to the same destination on case-insensitive systems.',
                    'zh-CN':
                        '修复大小写不敏感系统中，仅字母大小写不同的 MRPack 覆盖文件路径可能写入同一目标的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.11.0',
        version: '1.11.0',
        publishedAt: '2026-11-13',
        title: {
            'en-US': 'Axolotl Launcher 1.11.0',
            'zh-CN': 'Axolotl Launcher 1.11.0',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added a first-run setup flow for language, accounts, existing launcher data, Java, and appearance.',
                    'zh-CN':
                        '新增首次启动设置流程，支持配置语言、账号、已有启动器数据、Java 和外观。',
                },
                {
                    'en-US':
                        'Added Java discovery, manual selection, and downloads to first-run setup.',
                    'zh-CN': '首次启动设置新增 Java 检测、手动选择和下载功能。',
                },
                {
                    'en-US':
                        'Added the option to use detected .minecraft folders in place during first-run setup.',
                    'zh-CN': '首次启动设置新增使用已检测到的 .minecraft 文件夹原位置的选项。',
                },
                {
                    'en-US': 'Added Windows ARM64 release builds and update support.',
                    'zh-CN': '新增 Windows ARM64 版本及更新支持。',
                },
                {
                    'en-US':
                        'Added Banner Designer with layered patterns, dye replacement, undo, redo, and recent designs.',
                    'zh-CN': '新增旗帜设计器，支持图案分层、染料替换、撤销、重做和最近编辑记录。',
                },
                {
                    'en-US':
                        'Added banner import and export using design JSON, item data, and give commands for modern and older Minecraft versions.',
                    'zh-CN':
                        '新增旗帜设计 JSON、物品数据和给予命令的导入导出，支持现代及旧版 Minecraft 语法。',
                },
                {
                    'en-US':
                        'Added schematic discovery from Reden, BuildSchematics, and Shimu Space, with project details, previews, and installation into instances.',
                    'zh-CN':
                        '新增 Reden、BuildSchematics 和拾幕空间投影资源浏览，支持查看详情、预览和安装到实例。',
                },
                {
                    'en-US':
                        'Added Shimu Space account connections with browser authorization, connection checks, and disconnection controls.',
                    'zh-CN': '新增拾幕空间账号关联，支持浏览器授权、连接检查和断开关联。',
                },
                {
                    'en-US': 'Added block state editing for selected blocks in Schematic Workshop.',
                    'zh-CN': '投影工坊新增所选方块的状态编辑功能。',
                },
                {
                    'en-US':
                        'Added player skin lookup by Java player name or UUID, with PNG downloads and importing into saved skins.',
                    'zh-CN':
                        '新增按 Java 版玩家名或 UUID 查询皮肤，支持下载 PNG 和添加到已保存皮肤。',
                },
                {
                    'en-US':
                        'Added skin editor draft autosaving, recovery, configurable save intervals, and warnings before leaving with unsaved changes.',
                    'zh-CN': '皮肤编辑器新增草稿自动保存、恢复、保存间隔设置和未保存修改离开提醒。',
                },
                {
                    'en-US': 'Added texture export from the skin editing dialog.',
                    'zh-CN': '皮肤编辑界面新增纹理导出功能。',
                },
                {
                    'en-US':
                        'Added image editing in Studio with cropping, drawing, highlighting, shapes, text, erasing, undo, and redo.',
                    'zh-CN':
                        'Studio 新增图片编辑功能，支持裁剪、绘画、高亮、形状、文字、擦除、撤销和重做。',
                },
                {
                    'en-US':
                        'Added image zoom, actual-size, and fit-to-window controls in Studio previews.',
                    'zh-CN': 'Studio 图片预览新增缩放、原始尺寸和适应窗口功能。',
                },
                {
                    'en-US':
                        'Added opening instance .litematic and .schem files directly from Studio in Schematic Workshop.',
                    'zh-CN':
                        '新增从 Studio 直接使用投影工坊打开实例中的 .litematic 和 .schem 文件。',
                },
                {
                    'en-US':
                        'Added MCP tools for instances, content, Java, backups, worlds, accounts, dedicated servers, and launcher maintenance.',
                    'zh-CN':
                        '新增实例、内容、Java、备份、世界、账号、独立服务器和启动器维护等 MCP 工具。',
                },
                {
                    'en-US':
                        'Added MCP launcher interface observation, with screenshots and interface controls available in full access mode.',
                    'zh-CN': '新增 MCP 启动器界面观察功能，完全访问模式下可截图并操作启动器界面。',
                },
                {
                    'en-US':
                        'Added settings file import, export, and cleanup, including exports containing only differences from default settings.',
                    'zh-CN': '新增设置文件导入、导出和清理，支持仅导出与默认设置不同的配置。',
                },
                {
                    'en-US':
                        'Added deployment-provided settings documents and Home Manager configuration support.',
                    'zh-CN': '新增部署配置文档和 Home Manager 配置支持。',
                },
                {
                    'en-US':
                        'Added indicators showing which settings are supplied by deployment configuration.',
                    'zh-CN': '新增设置来源提示，显示由部署配置提供的设置项。',
                },
                {
                    'en-US':
                        "Added a default game language setting for an instance's first launch, with an option to follow the launcher language.",
                    'zh-CN': '新增实例首次启动时使用的默认游戏语言设置，支持跟随启动器语言。',
                },
                {
                    'en-US':
                        'Added a Windows option to launch Minecraft using java instead of javaw.',
                    'zh-CN': 'Windows 版新增使用 java 而非 javaw 启动 Minecraft 的选项。',
                },
                {
                    'en-US':
                        'Added a detailed instance library view and grouping by game directory.',
                    'zh-CN': '实例库新增详细列表视图和按游戏目录分组。',
                },
                {
                    'en-US': 'Added game directory selection when installing a modpack.',
                    'zh-CN': '安装整合包时新增游戏目录选择。',
                },
                {
                    'en-US':
                        'Added groups and category filters to Favorites, with selection of saved content for installation.',
                    'zh-CN': '收藏页面新增分组和类别筛选，支持选择已收藏内容进行安装。',
                },
                {
                    'en-US':
                        'Added options to favorite or unfavorite installed content from its row menu.',
                    'zh-CN': '内容页的项目菜单新增收藏和取消收藏选项。',
                },
                {
                    'en-US': 'Added drag-and-drop account ordering.',
                    'zh-CN': '新增通过拖拽调整账号顺序的功能。',
                },
                {
                    'en-US': 'Added MCIM as a preferred mirror option for Modrinth and CurseForge.',
                    'zh-CN': '新增将 MCIM 设为 Modrinth 和 CurseForge 首选镜像的选项。',
                },
                {
                    'en-US': 'Added Bili Index Translate as a translation provider.',
                    'zh-CN': '新增 Bili Index Translate 翻译服务。',
                },
                {
                    'en-US':
                        'Added diagnostic package export and diagnostic-link QR codes to the Minecraft crash window.',
                    'zh-CN': 'Minecraft 崩溃窗口新增诊断包导出和诊断链接二维码。',
                },
                {
                    'en-US':
                        'Added advanced download information and configurable forced multi-connection limits.',
                    'zh-CN': '新增高级下载信息和可配置的强制多连接下载上限。',
                },
                {
                    'en-US':
                        'Added a WebView2 installation prompt when the Windows installer cannot find the required runtime.',
                    'zh-CN': 'Windows 安装程序未检测到所需的 WebView2 运行时组件时，新增安装指引。',
                },
            ],
            changed: [
                {
                    'en-US':
                        "Redesigned Home's minimal and widget modes with a customizable launch card, calendar heatmap, and refreshed widget picker.",
                    'zh-CN':
                        '重新设计首页极简模式和小组件模式，新增可自定义启动卡片、日历热力图，并更新小组件选择界面。',
                },
                {
                    'en-US':
                        'Improved launcher background settings with cropping, recropping, animated WebP conversion, and options for oversized images.',
                    'zh-CN':
                        '优化启动器背景设置，支持裁剪、重新裁剪、动态背景转换为 WebP，以及处理过大图片的选项。',
                },
                {
                    'en-US':
                        'Enabled experimental forced multi-connection downloads by default while preserving explicitly saved preferences.',
                    'zh-CN': '默认启用实验性强制多连接下载，同时保留用户明确保存的设置。',
                },
                {
                    'en-US':
                        'Improved segmented download recovery on poor connections by retrying failed ranges without interrupting other ranges.',
                    'zh-CN': '优化弱网环境下的分段下载，重试失败分段时不再中断其他分段。',
                },
                {
                    'en-US': 'Improved launcher update downloads with parallel range requests.',
                    'zh-CN': '优化启动器更新下载，使用并行分段请求。',
                },
                {
                    'en-US':
                        'Improved content refresh by showing local files first, progressively loading online details, and retrying failed checks individually.',
                    'zh-CN':
                        '优化内容刷新，优先显示本地文件、逐步加载在线信息，并支持单独重试失败的检查。',
                },
                {
                    'en-US':
                        'Improved installation previews with clearer dependency conflicts, analysis stages, and cancellation.',
                    'zh-CN': '优化安装预览，提供更清晰的依赖冲突说明、分析阶段和取消操作。',
                },
                {
                    'en-US':
                        'Improved instance upgrade analysis with per-file compatibility progress and a stop control.',
                    'zh-CN': '优化实例升级分析，支持逐文件查看兼容性进度和停止分析。',
                },
                {
                    'en-US':
                        'Improved version selection by displaying releases page by page and retaining loaded results when a later page fails.',
                    'zh-CN': '优化版本选择，逐页显示版本，并在后续页面加载失败时保留已有结果。',
                },
                {
                    'en-US':
                        'Improved schematic and structure previews with sloped water and lava, waterlogged blocks, fluid transparency, and bubble columns.',
                    'zh-CN':
                        '优化投影与结构预览，支持水和岩浆的流动坡面、含水方块、流体透明度和气泡柱。',
                },
                {
                    'en-US':
                        'Improved Seed Map area analysis by displaying ore and loot results while the search is running.',
                    'zh-CN': '优化种子地图区域分析，在搜索过程中逐步显示矿物与战利品结果。',
                },
                {
                    'en-US':
                        'Improved the responsiveness of large content and file lists, project pages, and launcher startup.',
                    'zh-CN': '优化大型内容与文件列表、项目页面和启动过程的响应速度。',
                },
                {
                    'en-US':
                        'Improved launcher import detection by checking multiple launchers concurrently and displaying results as they become available.',
                    'zh-CN': '优化启动器导入检测，并行检查多个启动器并逐步显示检测结果。',
                },
                {
                    'en-US':
                        'Improved content browsing with remembered page sizes, collapsible folders, loading skeletons, and a repositioned back-to-top button.',
                    'zh-CN':
                        '优化内容浏览，记住每页数量，支持折叠文件夹，并调整加载骨架屏和返回顶部按钮。',
                },
                {
                    'en-US':
                        'Added ANSI colour rendering and complete source log export to the console.',
                    'zh-CN': '控制台新增 ANSI 颜色显示和完整源日志导出。',
                },
                {
                    'en-US':
                        'Improved LogShare uploads with compression and updated diagnostic responses.',
                    'zh-CN': '优化 LogShare 集成，压缩上传内容并适配更新后的诊断结果。',
                },
                {
                    'en-US':
                        'Temporarily paused cloud LogAgent analysis; local analysis remains available with a configured AI provider.',
                    'zh-CN': '暂时停用云端 LogAgent 分析；配置 AI 服务商后仍可使用本地分析。',
                },
                {
                    'en-US':
                        'Unified the Studio and file text editors on a shared, lazily loaded editor.',
                    'zh-CN': '统一 Studio 和文件文本编辑器，使用共享且按需加载的编辑器。',
                },
            ],
            removed: [
                {
                    'en-US':
                        'Removed upstream Modrinth account login and the associated friends and tunnel services.',
                    'zh-CN': '移除上游 Modrinth 账号登录及其关联的好友和隧道服务。',
                },
                {
                    'en-US': 'Removed upstream hosting and billing integrations.',
                    'zh-CN': '移除上游服务器托管和账单集成。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed installation and update tasks remaining active after workers stopped unexpectedly or losing recoverable state after failures.',
                    'zh-CN':
                        '修复安装与更新任务在执行过程意外停止后仍显示运行中，或失败后丢失可恢复状态的问题。',
                },
                {
                    'en-US':
                        'Fixed duplicate installation submissions creating repeated tasks and conflicting operations running against the same instance.',
                    'zh-CN': '修复重复提交安装产生重复任务，以及同一实例的冲突操作并行执行的问题。',
                },
                {
                    'en-US':
                        'Fixed modpack downloads repeatedly retrying remaining files and inaccurately reporting download or extraction progress.',
                    'zh-CN': '修复整合包下载反复重试剩余文件，以及下载或解压进度显示不准确的问题。',
                },
                {
                    'en-US':
                        'Fixed CurseForge modpack updates being rejected as stale and leaving replaced files in the instance.',
                    'zh-CN':
                        '修复 CurseForge 整合包更新被误判为过期，以及更新后被替换的旧文件残留的问题。',
                },
                {
                    'en-US':
                        'Fixed Minecraft asset batch failures stopping installation instead of retrying unresolved files individually.',
                    'zh-CN':
                        '修复 Minecraft 资源批量下载失败时直接停止安装，而不是单独重试未完成文件的问题。',
                },
                {
                    'en-US':
                        'Fixed downloads remaining slow or timing out without falling back to system DNS when DoH was enabled.',
                    'zh-CN': '修复开启 DoH 后，部分下载持续低速或超时且未能回退到系统 DNS 的问题。',
                },
                {
                    'en-US':
                        'Fixed dependency analysis reporting false conflicts or waiting indefinitely, and improved failure explanations.',
                    'zh-CN': '修复依赖分析误报冲突或无限等待的问题，并改善失败原因说明。',
                },
                {
                    'en-US':
                        'Fixed manually imported content not being recognized as installed on Discover and content lists temporarily disappearing during refresh.',
                    'zh-CN':
                        '修复手动导入的内容未在发现页面被识别为已安装，以及内容列表刷新时短暂消失的问题。',
                },
                {
                    'en-US':
                        'Fixed content filters and selected releases being lost during installation.',
                    'zh-CN': '修复安装内容期间筛选条件和所选版本丢失的问题。',
                },
                {
                    'en-US':
                        'Fixed multi-loader mod names, versions, and compatibility warnings being read from the wrong loader metadata.',
                    'zh-CN':
                        '修复多加载器模组读取了错误加载器信息，导致名称、版本或兼容性提示不正确的问题。',
                },
                {
                    'en-US':
                        'Fixed content sorting by newest or oldest using filenames instead of file dates.',
                    'zh-CN': '修复内容页按最新或最旧排序时，仍按文件名排列的问题。',
                },
                {
                    'en-US':
                        "Fixed datapack updates selecting a project's mod JAR instead of a compatible datapack archive.",
                    'zh-CN':
                        '修复数据包更新错误选择同一项目的模组 JAR，而非兼容数据包压缩包的问题。',
                },
                {
                    'en-US':
                        'Fixed imported instance version detection, including prerelease identifiers and versions recorded in client JARs.',
                    'zh-CN': '修复导入实例时的版本识别，包括预发布标识和客户端 JAR 中记录的版本。',
                },
                {
                    'en-US':
                        'Fixed external instance exports recording incorrect Forge or NeoForge loader versions.',
                    'zh-CN': '修复导出外部实例时记录错误的 Forge 或 NeoForge 加载器版本的问题。',
                },
                {
                    'en-US':
                        'Fixed PCL CE instances not being detected when their configured path existed without a launcher executable.',
                    'zh-CN':
                        '修复 PCL CE 已配置的实例路径存在但没有启动器可执行文件时，无法检测到实例的问题。',
                },
                {
                    'en-US':
                        'Fixed instance upgrades remaining blocked after allowing prereleases when required dependencies also needed prerelease confirmation.',
                    'zh-CN':
                        '修复实例升级允许使用预发布版后，仍因预发布依赖无法确认而无法继续的问题。',
                },
                {
                    'en-US':
                        'Fixed image edits being saved to the wrong file or overwriting files changed outside Studio.',
                    'zh-CN': '修复 Studio 图片编辑保存到错误文件或覆盖外部修改的问题。',
                },
                {
                    'en-US':
                        'Fixed file saves marking edits made during the write as saved and navigation discarding changes after a failed save.',
                    'zh-CN':
                        '修复文件保存期间的新输入被误标为已保存，以及保存失败后离开页面丢弃修改的问题。',
                },
                {
                    'en-US':
                        'Fixed schematic exports losing container contents, entities, scheduled ticks, and source metadata.',
                    'zh-CN': '修复投影导出丢失容器物品、实体、计划刻和源元数据的问题。',
                },
                {
                    'en-US':
                        'Fixed schematic rotations and mirrors not consistently transforming entity positions, orientations, and biome data.',
                    'zh-CN': '修复投影旋转和镜像时，实体位置、朝向和生物群系数据未同步变换的问题。',
                },
                {
                    'en-US':
                        'Fixed exported modpacks declaring client or server restrictions that could cause installers to skip required files.',
                    'zh-CN':
                        '修复导出整合包附带客户端或服务端限制，导致安装器可能跳过所需文件的问题。',
                },
                {
                    'en-US':
                        'Fixed Windows portable updates requiring an installer and Linux updates selecting the wrong package type.',
                    'zh-CN':
                        '修复 Windows 便携版更新需要安装程序，以及 Linux 更新选择错误包类型的问题。',
                },
                {
                    'en-US':
                        'Fixed failed updates not being reported on the next launch and manual downloads opening the wrong release.',
                    'zh-CN': '修复更新失败后下次启动未显示提示，以及手动下载打开错误版本的问题。',
                },
                {
                    'en-US': 'Fixed unavailable Java runtimes being accepted for game launches.',
                    'zh-CN': '修复无效或不可用的 Java 运行环境仍被用于启动游戏的问题。',
                },
                {
                    'en-US':
                        'Fixed macOS Keychain prompts repeating for the same secret and blocking unrelated credential lookups.',
                    'zh-CN': '修复 macOS 钥匙串为同一凭据反复弹出提示，并阻塞其他凭据读取的问题。',
                },
                {
                    'en-US':
                        'Fixed switching the launcher data directory failing when the previous drive or directory was missing.',
                    'zh-CN': '修复原存储盘或目录丢失后，无法切换启动器数据目录的问题。',
                },
                {
                    'en-US':
                        'Fixed log export replacing source files and improved sensitive information redaction.',
                    'zh-CN': '修复日志导出可能替换源文件的问题，并改进敏感信息遮蔽。',
                },
                {
                    'en-US':
                        'Fixed crash guidance recommending more game memory when the system lacked physical memory or swap space.',
                    'zh-CN':
                        '修复系统物理内存或交换空间不足时，崩溃诊断仍建议增加游戏内存分配的问题。',
                },
                {
                    'en-US':
                        'Fixed instance launch progress not being shared across pages, which could allow duplicate launch attempts.',
                    'zh-CN': '修复实例启动进度未在各页面之间共享，可能导致重复尝试启动的问题。',
                },
                {
                    'en-US':
                        'Fixed game playtime being lost when process exit events arrived before pending updates.',
                    'zh-CN': '修复进程退出事件先于待处理更新到达时，游戏时长记录丢失的问题。',
                },
            ],
            security: [
                {
                    'en-US':
                        'Hardened archive imports against path traversal, Windows device names, alternate data streams, and ambiguous filenames.',
                    'zh-CN':
                        '加强压缩包导入路径校验，阻止目录穿越、Windows 设备名、备用数据流和歧义文件名。',
                },
                {
                    'en-US':
                        'Added before-and-after review of dangerous imported settings, with options to skip them or cancel the import.',
                    'zh-CN': '新增危险设置导入前后值对照，支持跳过危险设置或取消导入。',
                },
                {
                    'en-US':
                        'Protected Shimu Space authorization with PKCE and strengthened callback validation.',
                    'zh-CN': '为拾幕空间授权加入 PKCE 保护，并加强回调校验。',
                },
                {
                    'en-US':
                        'Hardened schematic installation path checks and prevented unintended replacement of existing files.',
                    'zh-CN': '加强投影安装路径检查，防止意外替换已有文件。',
                },
                {
                    'en-US': 'Updated dependencies to address known security vulnerabilities.',
                    'zh-CN': '更新依赖，修复已知安全漏洞。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.10.5',
        version: '1.10.5',
        publishedAt: '2026-10-31',
        title: {
            'en-US': 'Axolotl Launcher 1.10.5',
            'zh-CN': 'Axolotl Launcher 1.10.5',
        },
        changes: {
            fixed: [
                {
                    'en-US':
                        'Fixed log exports from Settings failing and creating empty ZIP files when an online account was saved in the launcher.',
                    'zh-CN': '修复添加在线账号后，从设置导出日志会失败并生成空 ZIP 文件的问题。',
                },
                {
                    'en-US':
                        'Fixed failed or cancelled log exports leaving incomplete files or overwriting existing log archives.',
                    'zh-CN': '修复日志导出失败或取消时留下不完整文件、覆盖已有日志包的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.10.4',
        version: '1.10.4',
        publishedAt: '2026-10-30',
        title: {
            'en-US': 'Axolotl Launcher 1.10.4',
            'zh-CN': 'Axolotl Launcher 1.10.4',
        },
        changes: {
            changed: [
                {
                    'en-US':
                        'Improved retries after recoverable modpack download failures by retaining the original incomplete instance and reusing verified files.',
                    'zh-CN':
                        '优化整合包下载失败后的重试，遇到可恢复的网络错误时保留原有未完成实例，并复用已校验的文件。',
                },
                {
                    'en-US':
                        'Improved CurseForge version loading by sharing duplicate requests and isolating cached results by filters and source settings.',
                    'zh-CN':
                        '优化 CurseForge 版本加载，合并重复请求，并按筛选条件和内容源设置隔离缓存结果。',
                },
                {
                    'en-US': 'Updated the built-in AI model catalog with MiniMax M3.1 Flash.',
                    'zh-CN': '更新内置 AI 模型列表，加入 MiniMax M3.1 Flash。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed Minecraft installation failing immediately when asset batch downloads could not complete, with individual downloads used for unresolved files.',
                    'zh-CN':
                        '修复 Minecraft 资源批量下载未完成时直接导致安装失败的问题，未完成的文件会回退到单独下载。',
                },
                {
                    'en-US':
                        'Fixed asset fallback downloads reusing corrupted same-size files and counting download progress incorrectly.',
                    'zh-CN':
                        '修复资源回退下载误用大小相同但内容损坏的文件，以及下载进度重复或遗漏计数的问题。',
                },
                {
                    'en-US':
                        'Fixed installation tasks remaining active after workers stopped unexpectedly and old worker results interfering with retried tasks.',
                    'zh-CN':
                        '修复安装任务在执行过程意外停止后仍显示运行中，以及旧执行结果干扰重试任务的问题。',
                },
                {
                    'en-US':
                        'Fixed cancellation racing with failure cleanup and already-committed installations being incorrectly treated as failed.',
                    'zh-CN':
                        '修复取消操作与失败清理相互冲突，以及已完成提交的安装被错误标记为失败的问题。',
                },
                {
                    'en-US':
                        'Fixed modpack installation errors showing unrelated extraction details instead of the actual Minecraft download failure.',
                    'zh-CN':
                        '修复整合包安装失败时显示无关的解压信息，而非实际 Minecraft 下载错误的问题。',
                },
                {
                    'en-US':
                        'Fixed instance imports being submitted before scanning finished or using stale scan results after import options changed.',
                    'zh-CN':
                        '修复实例扫描完成前即可提交导入，以及修改导入选项后仍使用旧扫描结果的问题。',
                },
                {
                    'en-US':
                        'Fixed resource analysis waiting indefinitely for requests or session locks, with timeouts that release pending work and allow retrying.',
                    'zh-CN':
                        '修复资源分析无限等待请求或会话锁的问题，超时后会释放等待中的任务并允许重试。',
                },
                {
                    'en-US':
                        'Fixed unavailable optional source associations blocking mod analysis or replacing an explicitly recorded project identity.',
                    'zh-CN':
                        '修复可选内容源关联不可用时阻塞模组分析，或替换已明确记录的项目身份的问题。',
                },
                {
                    'en-US':
                        'Fixed incomplete candidate metadata being treated as a confirmed conflict while preserving known dependency requirements and verified conflicts.',
                    'zh-CN':
                        '修复将不完整的候选文件信息误判为确定冲突的问题，同时保留已知依赖要求和已确认的冲突。',
                },
                {
                    'en-US':
                        'Fixed repeated or non-advancing CurseForge version pages causing endless queries or inconsistent version lists.',
                    'zh-CN':
                        '修复 CurseForge 版本分页重复或未向后推进时，查询无法结束或版本列表不一致的问题。',
                },
                {
                    'en-US':
                        'Fixed removing a specific favorite also removing saved counterparts from other content sources.',
                    'zh-CN': '修复取消某个项目的收藏时，同时移除其他内容源对应项目收藏的问题。',
                },
            ],
            security: [
                {
                    'en-US':
                        'Improved account credential protection by moving supported login secrets into the system credential store, with compatibility fallback when storage is unavailable.',
                    'zh-CN':
                        '加强账号凭据保护，将支持的登录凭据迁移到系统凭据库，并在无法存储时保留兼容路径。',
                },
                {
                    'en-US':
                        'Fixed an unreadable credential store being treated as empty, preventing diagnostic exports from proceeding without reliable account-secret redaction.',
                    'zh-CN':
                        '修复凭据库无法读取时被当作空库处理的问题，避免诊断导出在无法可靠隐藏账号凭据时继续执行。',
                },
                {
                    'en-US':
                        'Fixed known security vulnerabilities by updating zip and node-forge dependencies.',
                    'zh-CN': '更新 zip 和 node-forge 依赖，修复已知安全漏洞。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.10.3',
        version: '1.10.3',
        publishedAt: '2026-10-28',
        title: {
            'en-US': 'Axolotl Launcher 1.10.3',
            'zh-CN': 'Axolotl Launcher 1.10.3',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added persistent content refresh results with progress counts and targeted retries for failed checks.',
                    'zh-CN': '新增内容刷新结果持久保存、进度计数和失败项单独重试。',
                },
                {
                    'en-US':
                        'Added detailed instance upgrade analysis progress, including per-file compatibility results and a Stop analysis control.',
                    'zh-CN': '实例升级分析新增详细进度、逐文件兼容性结果和停止分析按钮。',
                },
                {
                    'en-US':
                        'Added progressive ore and loot results to Seed Map area analysis, with incomplete results clearly marked after cancellation.',
                    'zh-CN':
                        '种子地图区域分析新增矿物与战利品结果逐步显示，并在取消后明确标注结果尚不完整。',
                },
                {
                    'en-US':
                        'Added a saved cards-per-page preference for Discover that persists across launcher restarts.',
                    'zh-CN': '新增发现页面每页卡片数量记忆，重启启动器后仍保留所选设置。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Improved content refresh by displaying local files first, then progressively filling in project details and available updates.',
                    'zh-CN': '优化内容刷新，优先显示本地文件，再逐步补充项目信息和可用更新。',
                },
                {
                    'en-US':
                        'Improved repeated content scans by persistently caching file fingerprints and reusing verified installation results.',
                    'zh-CN': '优化重复内容扫描，持久缓存文件指纹，并复用已校验的安装结果。',
                },
                {
                    'en-US':
                        'Improved large mod list responsiveness by batching refresh requests, metadata lookups, and incremental display updates.',
                    'zh-CN':
                        '优化大型模组列表的响应，合并刷新请求、批量获取信息并分批更新显示结果。',
                },
                {
                    'en-US':
                        'Improved version pickers by showing each page as it arrives and retaining loaded versions when later pages need retrying.',
                    'zh-CN':
                        '优化版本选择器，逐页显示已加载版本，并在后续页面加载失败时保留已有结果供重试。',
                },
                {
                    'en-US':
                        'Improved Java selection, project version pages, and Worlds loading by displaying them before supplementary lookups finish.',
                    'zh-CN':
                        '优化 Java 选择器、项目版本页和世界页面加载，无需等待补充信息全部查询完成即可显示。',
                },
                {
                    'en-US':
                        'Improved launcher import detection by checking multiple launchers concurrently and displaying each result as it becomes available.',
                    'zh-CN': '优化启动器导入检测，并行检查多个启动器，发现可导入实例后立即显示。',
                },
                {
                    'en-US':
                        'Improved dependency previews with stage-specific progress and removal of dependencies discarded during later analysis rounds.',
                    'zh-CN': '优化依赖预览，显示当前分析阶段，并及时移除后续分析中不再需要的依赖。',
                },
                {
                    'en-US':
                        "Expanded CodeFlow's built-in model list to include all models listed in its Model Square.",
                    'zh-CN': '扩充 CodeFlow 内置模型列表，收录其模型广场中列出的全部模型。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed mod lists reordering while scrolling and completed refresh results disappearing during unstable scans or online failures.',
                    'zh-CN':
                        '修复模组列表滚动时重新排序，以及扫描不稳定或在线查询失败时已完成的刷新结果丢失的问题。',
                },
                {
                    'en-US':
                        'Fixed repeated direct updates conflicting with each other by queueing updates sequentially within the same instance.',
                    'zh-CN': '修复重复直接更新相互冲突的问题，同一实例的更新现在按顺序执行。',
                },
                {
                    'en-US':
                        'Fixed choosing another version of installed content being treated as a new installation instead of replacing the existing entry.',
                    'zh-CN':
                        '修复为已安装内容选择其他版本时，被当作全新安装而非替换现有条目的问题。',
                },
                {
                    'en-US':
                        'Fixed false dependency conflicts caused by mod version ranges and compatibility constraints that could not be conclusively evaluated.',
                    'zh-CN': '修复模组版本范围解析和无法确定的兼容性约束导致的依赖冲突误报。',
                },
                {
                    'en-US':
                        'Fixed Update all using stale candidates from failed checks and modpack downgrade decisions being made before the installed version was known.',
                    'zh-CN':
                        '修复全部更新使用检查失败条目的旧候选版本，以及尚未确认已安装版本就判断整合包降级的问题。',
                },
                {
                    'en-US':
                        'Fixed dependency preview cancellation leaving analysis running, including repeated analysis after selections or instance content changed.',
                    'zh-CN':
                        '修复取消依赖预览后分析仍继续运行的问题，包括更改选择或实例内容后的重新分析。',
                },
                {
                    'en-US':
                        'Fixed canceled mod analysis publishing stale results and Seed Map ore scans continuing inside native processing loops.',
                    'zh-CN':
                        '修复已取消的模组分析仍提交过期结果，以及种子地图矿物扫描取消后仍在原生计算循环中继续运行的问题。',
                },
                {
                    'en-US':
                        'Fixed download tasks remaining in stale states and cancellation appearing unresponsive while progress checkpoints or cleanup were pending.',
                    'zh-CN':
                        '修复下载任务状态长时间未更新，以及等待进度保存或清理时取消操作看似无响应的问题。',
                },
                {
                    'en-US':
                        'Fixed CurseForge metadata requests waiting indefinitely for request slots, response bodies, or retry delays.',
                    'zh-CN':
                        '修复 CurseForge 信息请求因等待请求名额、响应内容或重试延迟而长时间无法结束的问题。',
                },
                {
                    'en-US':
                        'Fixed file saves marking edits made during the write as saved and navigation discarding changes after a failed save.',
                    'zh-CN':
                        '修复文件保存期间的新输入被误标为已保存，以及保存失败后离开页面丢弃修改的问题。',
                },
                {
                    'en-US':
                        'Fixed older file reads overwriting the editor after switching files and overlapping saves failing to preserve the latest edits.',
                    'zh-CN':
                        '修复切换文件后旧读取结果覆盖当前编辑器，以及连续保存未正确保留最新修改的问题。',
                },
                {
                    'en-US':
                        'Fixed log list refreshes and log text requests interfering with each other, including sharing the previous log while another was loading.',
                    'zh-CN':
                        '修复日志列表刷新与日志正文请求相互干扰，以及加载另一份日志时误分享上一份日志的问题。',
                },
                {
                    'en-US':
                        'Fixed background Java discovery replacing a user-started lookup and losing its results or errors.',
                    'zh-CN':
                        '修复后台 Java 检测替换用户主动发起的查询，导致查询结果或错误丢失的问题。',
                },
                {
                    'en-US':
                        'Fixed requested versions being selected incorrectly when version lists opened early, loaded slowly, or failed partway through.',
                    'zh-CN':
                        '修复版本列表提前打开、加载缓慢或中途失败时，未正确保留所请求版本选择的问题。',
                },
                {
                    'en-US':
                        'Fixed server status and Quick Play showing unavailable states before the Worlds page finished loading their required information.',
                    'zh-CN':
                        '修复世界页面尚未加载必要信息时，服务器状态和快速游玩被提前显示为不可用的问题。',
                },
            ],
            security: [
                {
                    'en-US': 'Fixed a known security vulnerability in the qs dependency.',
                    'zh-CN': '更新 qs 依赖，修复已知安全漏洞。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.10.2',
        version: '1.10.2',
        publishedAt: '2026-10-27',
        title: {
            'en-US': 'Axolotl Launcher 1.10.2',
            'zh-CN': 'Axolotl Launcher 1.10.2',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added local MCP connections with client setup, token authentication, session approval, and disconnection controls, currently limited to launcher information and session management.',
                    'zh-CN':
                        '新增本地 MCP 连接，支持客户端配置、令牌认证、会话审批与断开连接，当前仅提供启动器信息读取和会话管理。',
                },
                {
                    'en-US':
                        'Added FastAI to AI settings with a built-in provider configuration and model catalog.',
                    'zh-CN': 'AI 设置新增 FastAI 服务商，提供内置连接配置和模型列表。',
                },
                {
                    'en-US':
                        'Added modpack exports from linked Minecraft instances, using their actual game and loader versions.',
                    'zh-CN':
                        '新增关联 Minecraft 实例的整合包导出支持，使用实例实际的游戏与加载器版本。',
                },
                {
                    'en-US':
                        'Added an appearance setting to use the interface font for role nametags on the Skins page.',
                    'zh-CN': '外观设置新增皮肤页面角色名牌使用界面字体的选项。',
                },
                {
                    'en-US': 'Added a 2×3 size option for the Recent Projects home widget.',
                    'zh-CN': '首页“最近的项目”小组件新增 2×3 尺寸。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Improved Java detection by completing a deeper search of likely installation directories before prompting for a runtime download.',
                    'zh-CN': '优化 Java 检测，在提示下载运行环境前，先进一步扫描可能的安装目录。',
                },
                {
                    'en-US':
                        'Improved content update checks by scanning the whole instance in the background and continuing past slow individual requests.',
                    'zh-CN':
                        '优化内容更新检查，在后台扫描整个实例，避免单个缓慢请求阻塞其他检查结果。',
                },
                {
                    'en-US':
                        'Improved dependency analysis by reusing cached hashes and fingerprints for unchanged local files.',
                    'zh-CN':
                        '优化依赖分析，复用未变更本地文件的哈希与指纹缓存，减少重复读取和计算。',
                },
                {
                    'en-US':
                        'Improved content installation feedback with specific conflict details, failure reasons, and recovery suggestions.',
                    'zh-CN': '优化内容安装反馈，提供具体的冲突详情、失败原因和处理建议。',
                },
                {
                    'en-US':
                        'Improved download connection pooling and range scheduling to reduce slow completion of Minecraft downloads.',
                    'zh-CN': '优化下载连接池和分段调度，改善 Minecraft 下载收尾阶段缓慢的问题。',
                },
                {
                    'en-US':
                        'Simplified native instance imports to copy files, while keeping Minecraft folder linking as a separate choice.',
                    'zh-CN':
                        '简化原生实例导入流程，统一通过复制文件导入，并将 Minecraft 文件夹关联作为独立选项。',
                },
                {
                    'en-US':
                        'Temporarily disabled automatic onboarding while retaining manual tour replay.',
                    'zh-CN': '暂时关闭引导教程的自动弹出，保留手动重播入口。',
                },
                {
                    'en-US': 'Temporarily hid the Mod Translation entry in Lab.',
                    'zh-CN': '暂时隐藏实验室中的模组翻译入口。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        "Fixed isolated instance imports copying from the shared Minecraft directory instead of preserving the selected version's mods, configuration, and scripts.",
                    'zh-CN':
                        '修复版本隔离实例导入时错误复制共享 Minecraft 目录，导致所选版本的模组、配置和脚本未被正确保留的问题。',
                },
                {
                    'en-US':
                        'Fixed duplicate installation submissions creating repeated tasks and conflicting operations running against the same instance.',
                    'zh-CN': '修复重复提交安装产生重复任务，以及同一实例的冲突操作并行执行的问题。',
                },
                {
                    'en-US':
                        'Fixed interrupted content enable, disable, and deletion operations leaving files inconsistent with launcher records, with recovery for unfinished operations.',
                    'zh-CN':
                        '修复内容启用、禁用和删除操作中断后，文件与启动器记录不一致的问题，并支持恢复未完成的操作。',
                },
                {
                    'en-US':
                        'Fixed stale content scans overwriting newer file-operation results and refresh events being missed after operations.',
                    'zh-CN': '修复过期内容扫描覆盖较新文件操作结果，以及操作后遗漏刷新事件的问题。',
                },
                {
                    'en-US':
                        'Fixed content update checks being blocked by dependency installation planning before newer releases could be listed.',
                    'zh-CN': '修复内容更新检查被依赖安装分析阻塞，导致无法正常列出新版本的问题。',
                },
                {
                    'en-US':
                        'Fixed content version queries getting stuck, with timeout recovery, retry support, and protection against repeated submissions.',
                    'zh-CN': '修复内容版本查询卡住的问题，补充超时恢复、重试和防止重复提交的处理。',
                },
                {
                    'en-US':
                        'Fixed simultaneous world datapack changes overwriting each other and blocked writes while Minecraft holds the world open.',
                    'zh-CN':
                        '修复同时修改世界数据包时相互覆盖的问题，并在 Minecraft 占用世界期间阻止写入。',
                },
                {
                    'en-US':
                        'Fixed unreadable worlds disappearing from datapack lists and unreadable datapack states being treated as known values.',
                    'zh-CN':
                        '修复无法读取的世界从数据包列表中消失，以及读取失败的数据包状态被当作确定值处理的问题。',
                },
                {
                    'en-US':
                        'Fixed ZIP datapack enable states being confused with same-named folders.',
                    'zh-CN': '修复 ZIP 数据包的启用状态与同名文件夹混淆的问题。',
                },
                {
                    'en-US':
                        'Fixed empty or invalid window dimensions being saved, restoring the stored value while keeping the edited field focused.',
                    'zh-CN':
                        '修复窗口宽高为空或无效时仍被保存的问题，恢复已保存的值并保留输入框焦点。',
                },
                {
                    'en-US':
                        'Fixed home widget editing controls shifting on hover or extending beyond their available space.',
                    'zh-CN': '修复首页小组件编辑栏悬停时抖动或超出可用区域的问题。',
                },
            ],
            security: [
                {
                    'en-US':
                        'Fixed known security vulnerabilities in zod and basic-ftp dependencies.',
                    'zh-CN': '更新 zod 和 basic-ftp 依赖，修复已知安全漏洞。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.10.1',
        version: '1.10.1',
        publishedAt: '2026-10-25',
        title: {
            'en-US': 'Axolotl Launcher 1.10.1',
            'zh-CN': 'Axolotl Launcher 1.10.1',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added support for importing and launching MultiMC modpacks containing JAR mods.',
                    'zh-CN': '新增包含 JAR Mod 的 MultiMC 整合包导入与启动支持。',
                },
                {
                    'en-US':
                        'Added separate coordinate inputs with absolute, relative, and local modes to Command Generator.',
                    'zh-CN': '命令生成器新增独立坐标输入框，支持绝对坐标、相对坐标和局部坐标切换。',
                },
                {
                    'en-US':
                        'Added version-aware block, effect, and advancement pickers to Command Generator.',
                    'zh-CN': '命令生成器新增按游戏版本筛选的方块、状态效果和进度选择器。',
                },
                {
                    'en-US':
                        'Added searchable command aliases and links to the corresponding Minecraft Wiki documentation in Command Generator.',
                    'zh-CN': '命令生成器新增命令别名搜索，以及对应的 Minecraft Wiki 文档链接。',
                },
                {
                    'en-US':
                        'Added purchase and profile activation guidance when a Microsoft account has no Minecraft: Java Edition profile.',
                    'zh-CN': '新增微软账号缺少 Minecraft Java 版档案时的购买与档案激活指引。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Improved Discover loading by displaying the page before search initialization and keeping existing results visible during refresh.',
                    'zh-CN':
                        '优化发现页面加载，在搜索初始化完成前显示页面，并在刷新期间保留已有结果。',
                },
                {
                    'en-US':
                        'Improved project navigation by showing titles first and progressively loading descriptions, media, and versions across supported content sources.',
                    'zh-CN':
                        '优化各内容源的项目详情加载，优先显示标题，再逐步加载简介、媒体和版本信息。',
                },
                {
                    'en-US':
                        'Improved Favorites loading by refreshing project information progressively instead of waiting for all requests to finish.',
                    'zh-CN': '优化收藏页面加载，逐项刷新项目信息，无需等待全部请求完成。',
                },
                {
                    'en-US':
                        'Improved screenshot and skin page loading by deferring optional metadata and offscreen content.',
                    'zh-CN': '优化截图与皮肤页面加载，延后获取非必要信息和渲染屏幕外内容。',
                },
                {
                    'en-US':
                        'Improved content installation and update preparation by batching metadata requests and reusing resolved dependency files.',
                    'zh-CN': '优化内容安装与更新准备，批量获取文件信息并复用已选定的依赖文件。',
                },
                {
                    'en-US':
                        'Improved Minecraft asset download concurrency and modpack download scheduling, with delays between automatic retry passes.',
                    'zh-CN':
                        '优化 Minecraft 资源下载并发和整合包下载调度，并为自动重试加入退避等待。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed enabling or disabling content overwriting an existing file with the same target name.',
                    'zh-CN': '修复启用或禁用内容时覆盖同名目标文件的问题。',
                },
                {
                    'en-US':
                        'Fixed unnecessary replacements of enabled, compatible dependencies when installing additional content.',
                    'zh-CN': '修复安装新内容时不必要地替换已启用且兼容的依赖版本的问题。',
                },
                {
                    'en-US':
                        'Fixed false dependency conflicts and content update indicators disappearing after refresh.',
                    'zh-CN': '修复依赖冲突误报，以及刷新后内容更新标记丢失的问题。',
                },
                {
                    'en-US':
                        'Fixed missing file metadata being left unresolved when a batch response omitted requested files.',
                    'zh-CN': '修复批量查询遗漏部分文件后，未继续单独获取其信息的问题。',
                },
                {
                    'en-US':
                        'Fixed installed instances unnecessarily depending on online version catalogs when valid local launch profiles were available.',
                    'zh-CN':
                        '修复已安装实例存在有效本地启动配置时，仍不必要地依赖在线版本列表的问题。',
                },
                {
                    'en-US':
                        'Fixed Forge version lookup failures caused by cached metadata and incomplete version catalogs.',
                    'zh-CN': '修复缓存信息和不完整版本列表导致的 Forge 版本查询失败。',
                },
                {
                    'en-US':
                        'Fixed selected .minecraft folders being misidentified as launcher directories during import.',
                    'zh-CN': '修复导入时将选中的 .minecraft 文件夹误识别为启动器目录的问题。',
                },
                {
                    'en-US':
                        'Fixed importing MultiMC exports that contained component definitions but had not yet created a game directory.',
                    'zh-CN':
                        '修复仅包含组件定义、尚未生成游戏目录的 MultiMC 导出包无法导入的问题。',
                },
                {
                    'en-US':
                        'Fixed multiplayer server synchronization repeatedly duplicating entries and expanding server lists.',
                    'zh-CN': '修复多人游戏服务器同步时条目反复重复、列表持续膨胀的问题。',
                },
                {
                    'en-US':
                        'Fixed browse filters and navigation context being lost when switching installation targets or returning to Discover.',
                    'zh-CN': '修复切换安装目标或返回发现页面时，筛选条件和浏览上下文丢失的问题。',
                },
                {
                    'en-US':
                        'Fixed unclear search errors by explaining unsupported filters and sort orders with specific recovery suggestions.',
                    'zh-CN':
                        '修复搜索失败提示不明确的问题，为不受支持的筛选条件和排序方式提供具体调整建议。',
                },
                {
                    'en-US': 'Fixed project titles being lost when opening details from Favorites.',
                    'zh-CN': '修复从收藏打开项目详情时标题丢失的问题。',
                },
                {
                    'en-US':
                        'Fixed project loading failures caused by null fields in Modrinth metadata.',
                    'zh-CN': '修复 Modrinth 项目信息中的空值导致页面加载失败的问题。',
                },
                {
                    'en-US':
                        'Fixed Minecraft asset batch downloads not following redirects and download resource queue timeouts being reported as network errors.',
                    'zh-CN':
                        '修复 Minecraft 资源批量下载未跟随重定向，以及下载资源排队超时被误报为网络错误的问题。',
                },
                {
                    'en-US':
                        'Fixed the skin selector waiting on online requests and restored the nametag font.',
                    'zh-CN': '修复皮肤选择器被在线请求阻塞的问题，并恢复名称标签字体。',
                },
                {
                    'en-US':
                        'Fixed coordinate defaults and editing in Command Generator, including blocks appearing in unsupported game versions.',
                    'zh-CN':
                        '修复命令生成器的坐标默认值和编辑行为，以及方块出现在不支持的游戏版本中的问题。',
                },
                {
                    'en-US':
                        'Fixed empty-state messages confusing missing content with filtered results and deletion warnings not matching the selected content type.',
                    'zh-CN':
                        '修复空状态未区分无内容与筛选无结果，以及删除警告与所选内容类型不一致的问题。',
                },
            ],
            security: [
                {
                    'en-US':
                        'Fixed known security vulnerabilities by updating affected dependencies.',
                    'zh-CN': '更新受影响的依赖，修复已知安全漏洞。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.10.1-beta.1',
        version: '1.10.1-beta.1',
        publishedAt: '2026-10-24',
        title: {
            'en-US': 'Axolotl Launcher 1.10.1-beta.1',
            'zh-CN': 'Axolotl Launcher 1.10.1-beta.1',
        },
        changes: {
            changed: [
                {
                    'en-US':
                        'Updated the sticky instance bar on content details pages to match the frosted background on Discover.',
                    'zh-CN': '内容详情页的实例吸附栏改用与发现页一致的磨砂背景。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed slow opening of the Skin selector by showing saved skins before online updates finish.',
                    'zh-CN':
                        '修复皮肤选择器打开缓慢的问题，先显示已保存的皮肤，再在后台同步在线状态。',
                },
                {
                    'en-US':
                        'Fixed the player nametag in the Skin selector to use the bundled Minecraft font.',
                    'zh-CN':
                        '修复皮肤选择器中玩家模型顶部名称标签的字体，恢复为内置 Minecraft 字体。',
                },
                {
                    'en-US':
                        'Fixed launcher slowdowns with large screenshot folders by loading thumbnails only for visible images and the next two.',
                    'zh-CN':
                        '修复截图文件夹包含大量高分辨率图片时启动器卡顿的问题，仅加载可见截图及下方两张的缩略图。',
                },
                {
                    'en-US':
                        'Fixed instance pages freezing when an instance contains thousands of schematic files.',
                    'zh-CN': '修复实例包含数千个投影文件时，打开实例页面长时间卡死的问题。',
                },
                {
                    'en-US':
                        'Fixed instance content waiting for online details before appearing, with local content now shown first and links added in the background.',
                    'zh-CN':
                        '修复实例内容等待联网信息获取完毕才显示的问题，改为先显示本地内容，再在后台补全关联信息和链接。',
                },
                {
                    'en-US': 'Fixed slow opening of Java settings for instances.',
                    'zh-CN': '修复实例 Java 设置打开缓慢的问题。',
                },
                {
                    'en-US':
                        'Fixed slow mod details when opened from an instance, including aggregated Modrinth and CurseForge descriptions.',
                    'zh-CN':
                        '修复从实例打开模组详情时加载缓慢的问题，包括 Modrinth 与 CurseForge 聚合简介。',
                },
                {
                    'en-US': 'Fixed excessive width in the instance three-dot action menu.',
                    'zh-CN': '修复实例页面三点操作菜单过宽的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.10.0',
        version: '1.10.0',
        publishedAt: '2026-10-23',
        title: {
            'en-US': 'Axolotl Launcher 1.10.0',
            'zh-CN': 'Axolotl Launcher 1.10.0',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added local LogAgent crash analysis using a configured AI model to read and search relevant log excerpts.',
                    'zh-CN':
                        '新增本地 LogAgent 崩溃分析，使用配置的 AI 模型读取和搜索相关日志片段。',
                },
                {
                    'en-US':
                        'Added per-analysis switching between local LogAgent and cloud LogShare.',
                    'zh-CN': '新增单次分析来源切换，支持选择本地 LogAgent 或云端 LogShare。',
                },
                {
                    'en-US':
                        'Added live investigation steps and streaming diagnostic replies when supported by the AI provider.',
                    'zh-CN': '新增实时调查步骤，并在 AI 服务支持时逐步显示诊断回复。',
                },
                {
                    'en-US':
                        'Added connection tests with proxy and direct modes, DNS details, response times, download samples, and copyable reports.',
                    'zh-CN':
                        '新增网络连接测试，支持代理与直连模式、DNS 详情、响应时间、下载采样和报告复制。',
                },
                {
                    'en-US':
                        'Added an option to include fresh network diagnostics when exporting log packages.',
                    'zh-CN': '新增导出日志包时附带即时网络诊断结果的选项。',
                },
                {
                    'en-US':
                        'Added support for importing and launching MultiMC packs with custom components and bundled libraries, including GTNH packs.',
                    'zh-CN':
                        '新增包含自定义组件和附带库文件的 MultiMC 整合包导入与启动支持，包括 GTNH 整合包。',
                },
                {
                    'en-US':
                        'Added custom CurseForge API key configuration with saving, validation, and key-source status.',
                    'zh-CN': '新增自定义 CurseForge API 密钥设置，支持保存、验证和查看密钥来源。',
                },
                {
                    'en-US':
                        'Added Command Generator in Lab with version selection, argument editors, item selection, NBT editing, execution chains, and presets.',
                    'zh-CN':
                        '实验室新增命令生成器，支持版本选择、参数编辑、物品选择、NBT 编辑、执行链和预设。',
                },
                {
                    'en-US':
                        'Added Minecraft 26.x command generation and support for item component syntax introduced in Minecraft 1.20.5.',
                    'zh-CN':
                        '新增 Minecraft 26.x 命令生成，以及 Minecraft 1.20.5 起的物品组件语法支持。',
                },
                {
                    'en-US': 'Added Minecraft 26.3 brewing recipes to Recipe Generator.',
                    'zh-CN': '配方生成器新增 Minecraft 26.3 酿造配方。',
                },
                {
                    'en-US':
                        'Added Minecraft 26.3 support to Seed Map and its mineral predictions.',
                    'zh-CN': '种子地图及矿物预测新增 Minecraft 26.3 支持。',
                },
                {
                    'en-US':
                        'Added structure details with map projections, split previews, and version-specific block models.',
                    'zh-CN': '新增结构详情，支持地图投影、分栏预览和对应游戏版本的方块模型。',
                },
                {
                    'en-US':
                        'Added ancient city layout previews, supported loot predictions, and stronghold portal-room highlighting.',
                    'zh-CN': '新增远古城市布局预览、受支持战利品预测和要塞传送门房间高亮。',
                },
                {
                    'en-US':
                        'Added textured 3D underground exploration with progressive terrain loading and selectable display layers.',
                    'zh-CN': '新增带纹理的地下三维探索，支持逐步加载地形和切换显示图层。',
                },
                {
                    'en-US':
                        'Added selected-area mineral candidate counts and item searches across predicted loot in supported containers.',
                    'zh-CN': '新增选区矿物候选方块统计，以及受支持容器中的预测战利品搜索。',
                },
                {
                    'en-US': 'Added NeoForge server creation, installation, and management.',
                    'zh-CN': '新增 NeoForge 服务器创建、安装和管理。',
                },
                {
                    'en-US':
                        'Added an interactive server terminal with search, output export, and fullscreen controls.',
                    'zh-CN': '新增交互式服务器终端，支持搜索、导出输出和全屏显示。',
                },
                {
                    'en-US':
                        'Added configurable server stop commands, including Ctrl+C, with changes taking effect immediately.',
                    'zh-CN': '新增可配置的服务器停止命令，支持 Ctrl+C，保存后立即生效。',
                },
                {
                    'en-US':
                        'Added explicit options to install selected content without dependency checks or skip unwritable files.',
                    'zh-CN':
                        '新增明确的强制安装选项，支持跳过依赖检查而仅安装所选内容，或跳过无法写入的文件。',
                },
                {
                    'en-US':
                        'Added a localized explanation when file operations fail because another program is using the file.',
                    'zh-CN': '新增文件被其他程序占用时的本地化错误说明。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Improved startup responsiveness with background connectivity checks, deferred backup maintenance, and on-demand language dictionaries.',
                    'zh-CN': '通过后台连通性检查、延后备份维护和按需加载语言字典，改善启动响应。',
                },
                {
                    'en-US':
                        'Improved lightweight mode by pausing background services, reclaiming idle multiplayer connections, and trimming the launcher working set on Windows.',
                    'zh-CN':
                        '改进轻量模式，暂停后台服务、回收空闲联机连接，并在 Windows 上缩减启动器工作集。',
                },
                {
                    'en-US':
                        'Improved download throughput and slow-connection recovery with adaptive endpoint selection and coordinated connection limits.',
                    'zh-CN': '通过自适应下载节点选择和协调连接数量，改善下载吞吐与慢连接恢复。',
                },
                {
                    'en-US':
                        'Improved dependency analysis with background cart analysis and reuse of completed results.',
                    'zh-CN': '改进依赖分析，支持购物车后台预分析并复用已完成结果。',
                },
                {
                    'en-US':
                        'Improved instance-list loading with batched metadata requests and reusable icon thumbnails.',
                    'zh-CN': '通过批量读取元数据和复用图标缩略图，改善实例列表加载。',
                },
                {
                    'en-US': 'Improved loader version list retrieval and caching.',
                    'zh-CN': '改进加载器版本列表的获取速度和缓存处理。',
                },
                {
                    'en-US':
                        'Improved server console performance with incremental log updates and bounded history parsing.',
                    'zh-CN': '通过增量更新日志和限制历史日志解析量，改善服务器控制台性能。',
                },
                {
                    'en-US':
                        'Improved server cards, status indicators, startup controls, and loader-version loading feedback.',
                    'zh-CN': '改进服务器卡片、状态标记、启动控制和加载器版本加载提示。',
                },
                {
                    'en-US': 'Improved schematic editing performance by reusing unchanged chunks.',
                    'zh-CN': '通过复用未修改的区块，改善投影编辑性能。',
                },
                {
                    'en-US':
                        'Reduced memory use by releasing unused resource caches, skin previews, and operation plans.',
                    'zh-CN': '通过释放未使用的资源缓存、皮肤预览和操作计划，减少内存占用。',
                },
                {
                    'en-US':
                        'Improved Favorites loading by displaying cached projects before refreshing their information.',
                    'zh-CN': '改进收藏夹加载，先显示缓存项目，再刷新项目信息。',
                },
                {
                    'en-US':
                        'Improved Seed Map detail at different zoom levels, underground preview loading, and memory management.',
                    'zh-CN': '改进种子地图不同缩放级别的细节、地下预览加载和内存管理。',
                },
                {
                    'en-US':
                        'Improved Seed Map favorite markers with clearer pins, collision-aware labels, and more accurate selection.',
                    'zh-CN':
                        '改进种子地图收藏标记，提供更清晰的图钉、避让重叠的标签和更准确的选择。',
                },
                {
                    'en-US':
                        'Updated schematic preview block models and textures for newer game versions.',
                    'zh-CN': '更新投影预览方块模型和纹理，以支持较新的游戏版本。',
                },
                {
                    'en-US':
                        'Reorganized crash analysis settings around analysis sources, diagnostic sharing, and progress display.',
                    'zh-CN': '重新组织崩溃分析设置，分别展示分析来源、诊断分享和进度显示选项。',
                },
                {
                    'en-US': "Increased the top bar's background blur to improve readability.",
                    'zh-CN': '增强顶部栏背景模糊，提高文字可读性。',
                },
                {
                    'en-US': 'Aligned Favorites styling with Discover.',
                    'zh-CN': '统一收藏夹与发现页的样式。',
                },
                {
                    'en-US':
                        'Improved download details with task identifiers, file sources, and dedicated per-file information.',
                    'zh-CN': '改进下载详情，显示任务标识、文件来源和独立文件信息。',
                },
                {
                    'en-US': 'Updated the CodeFlow endpoint and built-in AI model list.',
                    'zh-CN': '更新 CodeFlow 服务地址和内置 AI 模型列表。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed resource updates bypassing dependency review and missing required dependency checks.',
                    'zh-CN': '修复资源更新跳过依赖审查，以及遗漏必需依赖检查的问题。',
                },
                {
                    'en-US':
                        'Fixed cart installations not following dependency installation and download settings.',
                    'zh-CN': '修复购物车安装未正确遵循依赖安装和下载设置的问题。',
                },
                {
                    'en-US':
                        'Fixed dependency graphs and cross-source project mappings not reflecting confirmed resource relationships.',
                    'zh-CN': '修复依赖关系图与跨来源项目映射未正确反映已确认资源关系的问题。',
                },
                {
                    'en-US':
                        'Fixed local content reconciliation using the wrong game directory and external instance lists not refreshing on startup or focus.',
                    'zh-CN':
                        '修复本地内容未按实际游戏目录同步，以及外部实例列表未在启动或返回窗口时刷新的问题。',
                },
                {
                    'en-US':
                        'Fixed linked instances querying modpack and server metadata from the wrong resource provider.',
                    'zh-CN': '修复关联实例按错误资源来源查询整合包和服务器元数据的问题。',
                },
                {
                    'en-US':
                        'Fixed malformed or redacted Modrinth project URLs preventing metadata from loading.',
                    'zh-CN': '修复异常或已脱敏的 Modrinth 项目链接导致元数据加载失败的问题。',
                },
                {
                    'en-US':
                        'Fixed invalid characters in remote filenames causing downloads or updates to fail.',
                    'zh-CN': '修复远程文件名中的非法字符导致下载或更新失败的问题。',
                },
                {
                    'en-US':
                        'Fixed incomplete CurseForge catalogs being accepted for installation.',
                    'zh-CN': '修复安装流程接受不完整 CurseForge 文件目录的问题。',
                },
                {
                    'en-US':
                        'Fixed CurseForge modpacks containing world downloads failing to install.',
                    'zh-CN': '修复包含世界存档下载的 CurseForge 整合包无法安装的问题。',
                },
                {
                    'en-US':
                        'Fixed modpack retries and version changes potentially replacing existing player saves.',
                    'zh-CN': '修复重试安装或切换整合包版本时可能替换已有玩家存档的问题。',
                },
                {
                    'en-US':
                        'Fixed installation failures being reported as cancellations and retried tasks retaining outdated progress.',
                    'zh-CN': '修复安装失败被误报为取消，以及重试任务保留旧进度的问题。',
                },
                {
                    'en-US':
                        'Fixed inconsistent modpack archive progress and download progress regressing during file processing.',
                    'zh-CN': '修复整合包归档进度不同步，以及文件处理阶段下载进度回退的问题。',
                },
                {
                    'en-US':
                        'Fixed system proxy changes not being applied consistently to downloads and authentication requests.',
                    'zh-CN': '修复系统代理变更未一致应用于下载和认证请求的问题。',
                },
                {
                    'en-US':
                        'Fixed individual authentication-service failures being treated as a complete outage and proxy tests skipping required authentication checks.',
                    'zh-CN':
                        '修复个别认证服务失败被误判为整体断网，以及代理测试遗漏必需认证检查的问题。',
                },
                {
                    'en-US':
                        'Fixed download integrity checks, retry cooldowns, DNS fallback caching, and connection recovery.',
                    'zh-CN': '修复下载完整性校验、重试冷却、DNS 回退缓存和连接恢复问题。',
                },
                {
                    'en-US':
                        'Fixed instance name edits being lost or overwritten when switching settings tabs.',
                    'zh-CN': '修复切换设置标签页时实例名称修改丢失或被覆盖的问题。',
                },
                {
                    'en-US':
                        'Fixed settings search failing to reveal targets that were still loading.',
                    'zh-CN': '修复设置搜索无法定位仍在加载中的目标设置项的问题。',
                },
                {
                    'en-US': 'Fixed Minecraft news failing to load after connectivity recovered.',
                    'zh-CN': '修复网络恢复后 Minecraft 新闻仍无法加载的问题。',
                },
                {
                    'en-US': 'Fixed Codex provider credentials not being stored correctly.',
                    'zh-CN': '修复 Codex 服务凭据未正确保存的问题。',
                },
                {
                    'en-US':
                        'Fixed log exports replacing too much text with Minecraft token placeholders.',
                    'zh-CN': '修复日志导出中过多文本被替换为 Minecraft 令牌占位符的问题。',
                },
                {
                    'en-US':
                        'Fixed log searches disrupting syntax highlighting and long crash diagnostics becoming impossible to scroll.',
                    'zh-CN': '修复日志搜索破坏语法高亮，以及过长崩溃诊断无法滚动查看的问题。',
                },
                {
                    'en-US':
                        'Fixed inconsistent analysis sources, stale diagnostics, and delayed crash notifications replacing the current analysis workspace.',
                    'zh-CN':
                        '修复分析来源不一致、旧诊断残留，以及延迟崩溃通知替换当前分析工作区的问题。',
                },
                {
                    'en-US':
                        'Fixed LogAgent handling of parallel tool calls, unavailable tools, and final diagnostic replies.',
                    'zh-CN': '修复 LogAgent 对并行工具调用、不可用工具和最终诊断回复的处理。',
                },
                {
                    'en-US':
                        'Fixed lightweight-mode recovery state and process locks or background listeners not being released correctly.',
                    'zh-CN': '修复轻量模式恢复状态，以及进程锁和后台监听未正确释放的问题。',
                },
                {
                    'en-US':
                        'Fixed inherited Java options, launcher rendering variables, and Linux GPU fallbacks interfering with game launches.',
                    'zh-CN':
                        '修复继承的 Java 选项、启动器渲染变量和 Linux 显卡回退行为干扰游戏启动的问题。',
                },
                {
                    'en-US':
                        'Fixed native-library metadata merging and recognition of additional LWJGL platform names.',
                    'zh-CN': '修复原生库元数据合并，以及部分 LWJGL 平台名称识别问题。',
                },
                {
                    'en-US':
                        'Fixed title-bar navigation, instance controls, and Discover tools overflowing in narrow windows.',
                    'zh-CN': '修复窄窗口中标题栏导航、实例操作和发现页工具栏溢出的问题。',
                },
                {
                    'en-US':
                        'Fixed local modpacks being misclassified as unlinked and missing explicit unlink actions.',
                    'zh-CN': '修复本地整合包被误判为已解除关联，以及缺少显式解除关联操作的问题。',
                },
                {
                    'en-US':
                        'Fixed Favorites showing unavailable projects or changing pages prematurely during refresh.',
                    'zh-CN': '修复收藏夹刷新时误报项目不可用或提前切换页码的问题。',
                },
                {
                    'en-US':
                        'Fixed multiplayer tunnel connections remaining active after their listeners closed.',
                    'zh-CN': '修复联机隧道监听关闭后相关连接仍未释放的问题。',
                },
                {
                    'en-US':
                        'Fixed linked-instance worlds missing from Home lists or being sorted by unrelated timestamps.',
                    'zh-CN': '修复关联实例世界未出现在主页列表，或按无关时间排序的问题。',
                },
                {
                    'en-US':
                        'Fixed command argument ordering, version-specific syntax, and missing NBT presets.',
                    'zh-CN': '修复命令参数顺序、版本专用语法和 NBT 预设缺失的问题。',
                },
                {
                    'en-US':
                        'Fixed ancient city layouts, dimension markers, location highlights, and map movement when resizing structure details.',
                    'zh-CN':
                        '修复远古城市布局、维度标记、位置高亮，以及调整结构详情大小时地图偏移的问题。',
                },
                {
                    'en-US':
                        'Fixed modern data-pack metadata parsing and offline skin resource-pack compatibility.',
                    'zh-CN': '修复新版数据包元数据解析和离线皮肤资源包兼容性问题。',
                },
                {
                    'en-US': 'Fixed clipboard access in Skin Editor.',
                    'zh-CN': '修复皮肤编辑器无法使用剪贴板的问题。',
                },
                {
                    'en-US': 'Fixed CurseForge API key status and edits becoming inconsistent.',
                    'zh-CN': '修复 CurseForge API 密钥状态与编辑内容不同步的问题。',
                },
            ],
            security: [
                {
                    'en-US':
                        'Fixed path traversal risks in server file operations and modpack extraction and installation.',
                    'zh-CN': '修复服务器文件操作及整合包解压、安装中的路径穿越风险。',
                },
                {
                    'en-US':
                        'Updated TLS certificate validation to address the eMudhra certificate authority vulnerability.',
                    'zh-CN': '更新 TLS 证书校验依赖，修复与 eMudhra 证书颁发机构相关的安全漏洞。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.9.8',
        version: '1.9.8',
        publishedAt: '2026-10-13',
        title: {
            'en-US': 'Axolotl Launcher 1.9.8',
            'zh-CN': 'Axolotl Launcher 1.9.8',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added Shift-click range selection, group selection, and rectangle selection in Screenshot Center.',
                    'zh-CN': '截图中心新增 Shift 点击连续选择、分组选择和拖拽框选。',
                },
                {
                    'en-US':
                        'Added more URL Scheme abilities, including routes for opening launcher pages and settings.',
                    'zh-CN': '新增更多 URL Scheme 功能，包括打开启动器页面和设置项。',
                },
                {
                    'en-US':
                        'Added a confirmation gate and settings control for privileged URL Scheme actions.',
                    'zh-CN': '为高权限 URL Scheme 操作新增确认机制和设置开关。',
                },
                {
                    'en-US':
                        'Added support for importing arbitrary Minecraft game directories and resolving game directories from launcher paths.',
                    'zh-CN':
                        '新增任意 Minecraft 游戏目录导入，并支持从其他启动器路径解析游戏目录。',
                },
                {
                    'en-US': 'Added configurable DNS-over-HTTPS servers for downloads.',
                    'zh-CN': '新增可配置的 DNS over HTTPS 服务器，用于下载解析。',
                },
                {
                    'en-US':
                        'Added support for linking local servers to managed servers on the Home page, with an online-mode warning when needed.',
                    'zh-CN': '新增主页本地服务器与受管服务器关联功能，并在必要时提示正版验证冲突。',
                },
                {
                    'en-US':
                        'Added download history access from the action bar and improved download progress reporting.',
                    'zh-CN': '新增从操作栏访问下载历史，并改进下载进度显示。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Improved tooltip transitions with smooth appearance, dismissal, and movement between related controls.',
                    'zh-CN': '改进工具提示的出现、收回和相关控件之间切换时的过渡动画。',
                },
                {
                    'en-US':
                        'Improved armor preview controls to fit narrow windows and show tooltips consistently.',
                    'zh-CN': '改进盔甲预览控件在窄窗口中的布局，并统一工具提示显示。',
                },
                {
                    'en-US':
                        'Improved content loading by avoiding repeated instance scans and reducing delays during file verification.',
                    'zh-CN': '改进内容加载，避免重复扫描实例，并减少文件校验时的等待。',
                },
                {
                    'en-US': 'Updated the available AI model list.',
                    'zh-CN': '更新可用 AI 模型列表。',
                },
                {
                    'en-US':
                        'Instances imported from a .minecraft folder now prefer using that folder directly.',
                    'zh-CN': '从 .minecraft 文件夹导入实例时，现在会优先直接使用该文件夹。',
                },
                {
                    'en-US':
                        'Improved download reliability and performance with adaptive HTTP/2 connections, shared transfer budgets, verified checkpoints, and better fallback scheduling.',
                    'zh-CN':
                        '通过自适应 HTTP/2 连接、共享传输配额、校验检查点和改进的回退调度，提升下载可靠性和性能。',
                },
                {
                    'en-US':
                        'Improved content installation by batching shared objects and avoiding redundant metadata and local-pack processing.',
                    'zh-CN':
                        '通过批量处理共享对象，减少重复元数据查询和本地整合包处理，改进内容安装流程。',
                },
                {
                    'en-US':
                        'Improved instance launch and import handling for external game directories and loader runtime artifacts.',
                    'zh-CN': '改进外部游戏目录和加载器运行时文件的实例启动与导入处理。',
                },
            ],
            fixed: [
                {
                    'en-US': 'Fixed instance group edits overwriting membership in other groups.',
                    'zh-CN': '修复修改实例分组时覆盖其他分组关系的问题。',
                },
                {
                    'en-US':
                        'Fixed hidden selections remaining eligible for deletion after filtering, and added the confirmed instance list to the deletion dialog.',
                    'zh-CN':
                        '修复筛选后隐藏的已选实例仍参与删除的问题，并在删除确认对话框中显示目标实例列表。',
                },
                {
                    'en-US':
                        'Fixed group dialogs losing drafts after failed submissions and displaying incomplete selection states.',
                    'zh-CN': '修复分组提交失败后丢失弹窗草稿，以及目标选择状态显示不完整的问题。',
                },
                {
                    'en-US':
                        'Fixed settings edits overwriting newer changes made in other settings panels.',
                    'zh-CN': '修复设置编辑覆盖其他设置面板中较新修改的问题。',
                },
                {
                    'en-US':
                        'Fixed explicit false window overrides being treated as inherited settings and unrelated window fields being overwritten.',
                    'zh-CN':
                        '修复明确关闭的窗口选项被识别为继承设置，以及无关窗口字段被覆盖的问题。',
                },
                {
                    'en-US':
                        'Fixed environment variable editors corrupting values containing equals signs or empty values.',
                    'zh-CN': '修复环境变量编辑器破坏包含等号或空值的合法内容的问题。',
                },
                {
                    'en-US':
                        'Fixed sliders replacing zero with the minimum value and mishandling decimal or invalid numeric input.',
                    'zh-CN': '修复滑块将零替换为最小值，以及小数和无效数值输入处理错误的问题。',
                },
                {
                    'en-US':
                        'Fixed recipe row copy and delete actions targeting the selected recipe instead of the clicked row.',
                    'zh-CN': '修复配方行的复制和删除操作错误地作用于当前选中配方的问题。',
                },
                {
                    'en-US': 'Fixed file deletion conflicting with automatic saves in File Studio.',
                    'zh-CN': '修复文件工作室中文件删除与自动保存发生冲突的问题。',
                },
                {
                    'en-US':
                        'Fixed delayed schematic edits and resource loads overwriting the current workspace after switching files or versions.',
                    'zh-CN':
                        '修复切换文件或版本后，延迟完成的投影编辑和资源加载覆盖当前工作区的问题。',
                },
                {
                    'en-US':
                        'Fixed delayed requests updating pages after switching instances, accounts, or project versions.',
                    'zh-CN': '修复切换实例、账户或项目版本后，旧请求结果仍更新当前页面的问题。',
                },
                {
                    'en-US':
                        "Fixed skin previews retaining the previous account's skin after switching accounts.",
                    'zh-CN': '修复切换账户后皮肤预览仍显示旧账户皮肤的问题。',
                },
                {
                    'en-US':
                        'Fixed historical logs displaying the wrong file after rapid switching, with incorrect loading and empty states.',
                    'zh-CN':
                        '修复快速切换历史日志时显示错误文件，以及加载状态和空内容处理异常的问题。',
                },
                {
                    'en-US': 'Fixed dependency graph connections not aligning with compact nodes.',
                    'zh-CN': '修复依赖关系图连接线与紧凑节点不对齐的问题。',
                },
                {
                    'en-US':
                        'Fixed instance cards and context menus showing inconsistent running states.',
                    'zh-CN': '修复实例卡片与右键菜单显示不一致运行状态的问题。',
                },
                {
                    'en-US':
                        'Fixed the recipe installation dialog closing before installation completed and hiding installation failures.',
                    'zh-CN': '修复配方安装对话框在安装完成前关闭，以及安装失败未显示的问题。',
                },
                {
                    'en-US':
                        'Fixed optional dependencies being installed automatically during content updates.',
                    'zh-CN': '修复内容更新时自动安装可选依赖的问题。',
                },
                {
                    'en-US':
                        'Fixed downloads using retired Modrinth CDN and Tianpao mirror addresses by restoring supported official URLs.',
                    'zh-CN':
                        '修复使用已停用 Modrinth CDN 和天炮镜像地址的下载，将可恢复的地址转换为官方地址。',
                },
                {
                    'en-US':
                        'Fixed Minecraft versions with universal operating-system rules failing to load.',
                    'zh-CN': '修复包含 universal 操作系统规则的 Minecraft 版本无法加载的问题。',
                },
                {
                    'en-US':
                        'Fixed inaccessible instance folders preventing Screenshot Center from loading other screenshots.',
                    'zh-CN': '修复无法访问的实例目录导致截图中心无法加载其他截图的问题。',
                },
                {
                    'en-US': 'Fixed Escape closing both a dropdown and its parent dialog at once.',
                    'zh-CN': '修复按一次 Escape 同时关闭下拉菜单和父级弹窗的问题。',
                },
                {
                    'en-US':
                        "Fixed closing menus releasing an open dialog's scroll lock and delayed close actions hiding reopened dialogs.",
                    'zh-CN':
                        '修复关闭菜单解除仍打开弹窗的滚动锁，以及延迟关闭操作隐藏重新打开弹窗的问题。',
                },
                {
                    'en-US':
                        'Fixed dropdowns extending beyond the window and overflow menus skipping items during keyboard navigation.',
                    'zh-CN': '修复下拉菜单越过窗口边界，以及溢出菜单键盘导航跳过菜单项的问题。',
                },
                {
                    'en-US':
                        'Fixed context menus mishandling disabled regions and separators, and restored native editing menus inside editable fields.',
                    'zh-CN':
                        '修复右键菜单对禁用区域和分隔项的处理，并恢复可编辑输入框中的原生编辑菜单。',
                },
                {
                    'en-US': 'Fixed selected text losing its Copy context menu.',
                    'zh-CN': '修复选中文字后无法通过右键菜单复制的问题。',
                },
                {
                    'en-US':
                        'Fixed truncated-text and calendar tooltips failing to update or follow their targets, and tooltips collapsing into narrow strips.',
                    'zh-CN':
                        '修复截断文本和日历工具提示未更新或未跟随目标，以及提示被压缩成细长条的问题。',
                },
                {
                    'en-US':
                        'Fixed dropdown widths and input attributes behaving inconsistently across settings and forms.',
                    'zh-CN': '修复设置和表单中下拉控件宽度及输入框属性行为不一致的问题。',
                },
                {
                    'en-US': 'Fixed Library child pages losing their sidebar navigation highlight.',
                    'zh-CN': '修复库页面子路由丢失左侧导航高亮的问题。',
                },
                {
                    'en-US':
                        'Fixed duplicate window borders with transparent backgrounds and missing color on the idle instance status dot.',
                    'zh-CN':
                        '修复透明背景下窗口边框重复，以及无运行中实例时状态圆点缺少颜色的问题。',
                },
                {
                    'en-US':
                        'Fixed accent color labels overlapping selection checks and inconsistent play-icon alignment.',
                    'zh-CN': '修复强调色选项文字与勾选标记重叠，以及播放图标对齐不一致的问题。',
                },
                {
                    'en-US':
                        'Fixed Copy and Paste context menus in Discover and Library search fields.',
                    'zh-CN': '修复发现页和库页面搜索框无法通过右键菜单复制、粘贴的问题。',
                },
                {
                    'en-US': 'Fixed proxy behavior when logging in with a Mojang account.',
                    'zh-CN': '修复使用代理登录 Mojang 账户时行为异常的问题。',
                },
                {
                    'en-US':
                        'Fixed multiple i18n strings that did not follow the localization specification.',
                    'zh-CN': '修复部分文案未遵循国际化规范的问题。',
                },
                {
                    'en-US':
                        'Fixed download cancellation, active navigation restoration, speed reporting, and connection recovery issues.',
                    'zh-CN': '修复下载取消、活动页面恢复、速度显示和连接恢复相关问题。',
                },
                {
                    'en-US':
                        'Fixed Minecraft launch failures caused by initialization errors, missing Java runtimes, and stale loader artifacts.',
                    'zh-CN':
                        '修复初始化错误、缺少 Java 运行时和过期加载器文件导致的 Minecraft 启动失败。',
                },
                {
                    'en-US':
                        'Fixed lightweight-mode window restoration, macOS titlebar behavior, server process tracking, and world filename handling.',
                    'zh-CN':
                        '修复轻量模式窗口恢复、macOS 标题栏、服务器进程跟踪和世界文件名处理问题。',
                },
            ],
            security: [
                {
                    'en-US':
                        'Added archive path validation to reject directory traversal entries in ZIP files and datapacks.',
                    'zh-CN': '新增归档路径校验，拒绝 ZIP 文件和数据包中的目录穿越条目。',
                },
                {
                    'en-US':
                        'Added validation for world names and restricted unnecessary plugin URL permissions.',
                    'zh-CN': '新增世界名称校验，并限制插件不必要的 URL 权限。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.9.7',
        version: '1.9.7',
        publishedAt: '2026-09-30',
        title: {
            'en-US': 'Axolotl Launcher 1.9.7',
            'zh-CN': 'Axolotl Launcher 1.9.7',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added Screenshot Center for browsing, previewing, editing, and organizing screenshots across instances.',
                    'zh-CN': '新增截图中心，支持跨实例浏览、预览、编辑和管理截图。',
                },
                {
                    'en-US':
                        'Added screenshot preview metadata and restored screenshot preview and editing actions.',
                    'zh-CN': '新增截图预览元数据，并恢复截图预览和编辑操作。',
                },
                {
                    'en-US':
                        'Added cross-instance synchronization for game options, resource-pack selections, hotbars, command history, server lists, locales, screenshots, and content files.',
                    'zh-CN':
                        '新增游戏选项、资源包选择、快捷栏、命令历史、服务器列表、语言、截图和内容文件的跨实例同步。',
                },
                {
                    'en-US': 'Added data-pack synchronization for linked instances.',
                    'zh-CN': '新增关联实例的数据包同步。',
                },
                {
                    'en-US':
                        'Added instance backup management with configurable repositories, exclusions, restore previews, and background operations.',
                    'zh-CN': '新增实例备份管理，支持配置备份仓库、排除规则、恢复预览和后台操作。',
                },
                {
                    'en-US':
                        'Added recovery of interrupted backup tasks after restarting the launcher.',
                    'zh-CN': '新增启动器重启后恢复中断备份任务的功能。',
                },
                {
                    'en-US':
                        'Added instance groups with creation, renaming, deletion, collapsing, drag-and-drop ordering, and batch management.',
                    'zh-CN': '新增实例分组，支持创建、重命名、删除、折叠、拖拽排序和批量管理。',
                },
                {
                    'en-US':
                        'Added Cleanroom loader support, including external-instance recognition and mrpack export.',
                    'zh-CN': '新增 Cleanroom 加载器支持，包括外部实例识别和 mrpack 导出。',
                },
                {
                    'en-US':
                        'Added custom interface and monospace font selection from installed system fonts.',
                    'zh-CN': '新增界面字体和等宽字体自定义选择，支持读取系统已安装字体。',
                },
                {
                    'en-US': 'Added armor and armor-trim rendering to the skin preview.',
                    'zh-CN': '新增皮肤预览中的盔甲和盔甲纹饰渲染。',
                },
                {
                    'en-US':
                        'Added local persistence for armor preview selections in the skin editor.',
                    'zh-CN': '新增皮肤编辑器盔甲预览选择的本地持久化。',
                },
                {
                    'en-US':
                        'Added structured crash-log analysis with selectable files, LogAgent insights, and separate log and analysis views.',
                    'zh-CN':
                        '新增结构化崩溃日志分析，支持选择日志文件、查看 LogAgent 结果以及分离的日志和分析视图。',
                },
                {
                    'en-US':
                        'Added a modern announcement center with categorized announcements and release history.',
                    'zh-CN': '新增现代化公告中心、公告分类和版本更新历史。',
                },
                {
                    'en-US': 'Added support for pinning local servers to the Home page.',
                    'zh-CN': '新增将本地服务器固定到主页的功能。',
                },
                {
                    'en-US':
                        'Added custom Minecraft window titles, launcher shortcut icons, desktop shortcut export, server pre-launch hooks, and additional URL scheme commands.',
                    'zh-CN':
                        '新增自定义 Minecraft 窗口标题、启动快捷方式图标、桌面快捷方式导出、服务器启动前钩子和更多 URL Scheme 命令。',
                },
                {
                    'en-US':
                        'Added an Experimental Features settings page with staged rollout controls.',
                    'zh-CN': '新增实验性功能设置页面和灰度发布控制。',
                },
                {
                    'en-US': 'Added an option to ignore SSL certificate errors when required.',
                    'zh-CN': '新增在必要时忽略 SSL 证书错误的选项。',
                },
                {
                    'en-US':
                        'Added Nix Flake, NixOS, and Home Manager support for building and installing the launcher.',
                    'zh-CN': '新增 Nix Flake、NixOS 和 Home Manager 构建及安装支持。',
                },
                {
                    'en-US': 'Added an Aliyun mirror for Maven Central libraries.',
                    'zh-CN': '新增 Maven Central 库文件的阿里云镜像。',
                },
            ],
            removed: [
                {
                    'en-US':
                        'Removed hard-coded announcement handling in favor of the announcement catalog.',
                    'zh-CN': '移除硬编码公告处理逻辑，统一使用公告目录。',
                },
                {
                    'en-US':
                        'Removed the remaining floating-vue integration and unused overlay styles.',
                    'zh-CN': '移除剩余的 floating-vue 集成和无用弹层样式。',
                },
                {
                    'en-US': 'Removed deprecated modal wrapper compatibility layers.',
                    'zh-CN': '移除已弃用的弹窗包装器兼容层。',
                },
                {
                    'en-US':
                        'Removed the obsolete terminal stack, Timeline, and related dependencies.',
                    'zh-CN': '移除废弃的终端栈、Timeline 及相关依赖。',
                },
                {
                    'en-US': 'Removed unused frontend components and legacy component aliases.',
                    'zh-CN': '移除未使用的前端组件和旧组件别名。',
                },
                {
                    'en-US': 'Removed the deprecated Input export alias and legacy button aliases.',
                    'zh-CN': '移除已弃用的 Input 导出别名和旧按钮别名。',
                },
                {
                    'en-US':
                        'Removed inactive pack synchronization helpers and obsolete installation message aliases.',
                    'zh-CN': '移除停用的整合包同步辅助逻辑和过时的安装消息别名。',
                },
                {
                    'en-US': 'Removed unnecessary Vue DevTools loading from production builds.',
                    'zh-CN': '移除生产构建中不必要的 Vue DevTools 加载。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Improved dependency-graph navigation, relationship clusters, selection, and performance for large graphs.',
                    'zh-CN': '改进依赖关系图的导航、关系分组、选择交互和大型关系图性能。',
                },
                {
                    'en-US':
                        'Improved content installation and updates by reducing redundant metadata requests and serializing database writes.',
                    'zh-CN': '改进内容安装和更新流程，减少重复元数据请求并串行化数据库写入。',
                },
                {
                    'en-US':
                        'Improved background content-change tasks with clearer progress, cancellation, and recovery behavior.',
                    'zh-CN': '改进内容变更后台任务的进度、取消和恢复行为。',
                },
                {
                    'en-US':
                        'Improved external-instance support across screenshots, assets, launch context, content roots, and CurseForge updates.',
                    'zh-CN':
                        '改进外部实例在截图、资源、启动上下文、内容根目录和 CurseForge 更新中的支持。',
                },
                {
                    'en-US':
                        'Improved backup, restore, and repository-move operations so they run in the background and survive launcher restarts.',
                    'zh-CN': '改进备份、恢复和备份仓库迁移，使其在后台运行并支持启动器重启后恢复。',
                },
                {
                    'en-US':
                        'Improved notification handling so dismissed notifications remain dismissed and empty centers stay hidden.',
                    'zh-CN': '改进通知处理，确保已关闭通知不再出现，并在通知为空时隐藏通知中心。',
                },
                {
                    'en-US':
                        'Refined settings pages with clearer subtitles, controls, dialogs, and navigation behavior.',
                    'zh-CN': '优化设置页面的副标题、控件、弹窗和导航行为。',
                },
                {
                    'en-US':
                        'Improved overlay, tooltip, popup-menu, and shared UI primitive behavior and styling.',
                    'zh-CN': '改进弹层、工具提示、弹出菜单和共享 UI 基础组件的行为与样式。',
                },
                {
                    'en-US':
                        'Improved skin-preview layouts and kept controls within bounds on small windows.',
                    'zh-CN': '改进皮肤预览布局，确保小窗口中的控件保持在预览范围内。',
                },
                {
                    'en-US':
                        'Improved crash diagnostics by reusing in-flight uploads, separating local analysis from log sharing, and exposing launcher crash logs.',
                    'zh-CN':
                        '改进崩溃诊断，复用进行中的上传任务，分离本地分析与日志分享，并显示启动器崩溃日志。',
                },
                {
                    'en-US':
                        'Improved Home page widgets, pinned-server layout, account greetings, and route-state retention.',
                    'zh-CN': '改进主页组件、固定服务器布局、账户问候语和路由状态保留。',
                },
                {
                    'en-US':
                        'Improved proxy propagation to Java and authentication reachability checks when a Mojang mirror is configured.',
                    'zh-CN': '改进系统代理向 Java 的传递，以及配置 Mojang 镜像时的认证可达性检测。',
                },
                {
                    'en-US':
                        'Improved release builds, Nix caching, frontend loading, and production asset loading performance.',
                    'zh-CN': '改进发布构建、Nix 缓存、前端加载和生产资源加载性能。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed external-instance screenshots failing to open or preview in Screenshot Center.',
                    'zh-CN': '修复外部实例截图无法在截图中心打开或预览的问题。',
                },
                {
                    'en-US':
                        'Fixed screenshot-directory resolution, missing screenshot IDs, preview flashing, and context-menu behavior.',
                    'zh-CN': '修复截图目录解析、截图 ID 缺失、预览闪烁和右键菜单行为问题。',
                },
                {
                    'en-US':
                        'Fixed linked instances retaining stale links or references to missing roots.',
                    'zh-CN': '修复关联实例残留过期链接或指向不存在根目录的问题。',
                },
                {
                    'en-US':
                        'Fixed synchronization of content, screenshots, backups, resource packs, options, server lists, hotbars, command history, and locales.',
                    'zh-CN':
                        '修复内容、截图、备份、资源包、游戏选项、服务器列表、快捷栏、命令历史和语言设置同步问题。',
                },
                {
                    'en-US':
                        'Fixed deleted-instance backups and suspended pack files not being cleaned up.',
                    'zh-CN': '修复删除实例后的备份和暂停同步的整合包文件未被清理的问题。',
                },
                {
                    'en-US':
                        'Fixed database deadlocks, recursive permit waits, dependency-edge races, and incorrect backup retention.',
                    'zh-CN': '修复数据库死锁、递归许可等待、依赖边竞争和备份保留策略错误。',
                },
                {
                    'en-US':
                        'Fixed content updates becoming stuck, failing to submit, reporting incorrect progress, or ignoring cancellation.',
                    'zh-CN': '修复内容更新卡住、无法提交、进度错误或无法取消的问题。',
                },
                {
                    'en-US':
                        'Fixed CurseForge updates losing resolved metadata or loader versions and misreading loader labels as game versions.',
                    'zh-CN':
                        '修复 CurseForge 更新丢失已解析元数据或加载器版本，以及错误识别加载器标签的问题。',
                },
                {
                    'en-US':
                        'Fixed install progress not including external assets and extraction progress not resetting correctly.',
                    'zh-CN': '修复安装进度未包含外部资源，以及进入解压阶段时进度未正确重置的问题。',
                },
                {
                    'en-US':
                        'Fixed repeated infinite loading while searching on the Discover and Browse pages.',
                    'zh-CN': '修复在发现页和浏览页搜索时反复无限加载的问题。',
                },
                {
                    'en-US':
                        'Fixed navigation becoming unavailable after entering Favorites, Discover, or Browse pages.',
                    'zh-CN': '修复进入收藏夹、发现页或浏览页后无法继续导航的问题。',
                },
                {
                    'en-US':
                        'Fixed online-account selection not being restored after network interruptions and new offline accounts not being selected immediately.',
                    'zh-CN': '修复网络中断后在线账户选择未恢复，以及新离线账户未立即选中的问题。',
                },
                {
                    'en-US':
                        'Fixed the launcher using an instance icon in the taskbar and using the wrong game directory for launch hooks.',
                    'zh-CN': '修复任务栏使用实例图标，以及启动钩子使用错误游戏目录的问题。',
                },
                {
                    'en-US':
                        'Fixed small-window skin controls overflowing the preview bounds and armor-tab focus remaining after navigation.',
                    'zh-CN': '修复小窗口皮肤控件溢出预览范围，以及切换盔甲标签页后焦点残留的问题。',
                },
                {
                    'en-US':
                        'Fixed armor-trim UVs, leggings mirroring, left-arm armor, armor corners, and transparent-skin rendering.',
                    'zh-CN':
                        '修复盔甲纹饰 UV、盔甲护腿镜像、左臂盔甲、盔甲边角和透明皮肤渲染问题。',
                },
                {
                    'en-US':
                        'Fixed popup menus opening in the wrong direction and multiple overlay placement regressions.',
                    'zh-CN': '修复弹出菜单打开方向错误和多个弹层定位回归问题。',
                },
                {
                    'en-US':
                        'Fixed crash-modal spacing, close-button placement, completed-analysis state, and log-panel layout issues.',
                    'zh-CN': '修复崩溃窗口间距、关闭按钮位置、分析完成状态和日志面板布局问题。',
                },
                {
                    'en-US':
                        'Fixed dismissed notifications returning and legacy notification states being handled incorrectly.',
                    'zh-CN': '修复已关闭通知重新出现以及旧版通知状态处理错误的问题。',
                },
                {
                    'en-US':
                        'Fixed the Home page pinned-server indentation, row stretching, persistence, and stale-response issues.',
                    'zh-CN': '修复主页固定服务器缩进、条目拉伸、保存和过期响应问题。',
                },
                {
                    'en-US':
                        'Fixed the Follow System Language button size, font-picker casing behavior, duplicate announcement entries, and screenshot-center color settings.',
                    'zh-CN':
                        '修复跟随系统语言按钮尺寸、字体选择大小写、公告重复条目和截图中心主色设置问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.9.7-beta.6',
        version: '1.9.7-beta.6',
        publishedAt: '2026-09-27',
        title: {
            'en-US': 'Axolotl Launcher 1.9.7-beta.6',
            'zh-CN': 'Axolotl Launcher 1.9.7-beta.6',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added a redesigned dependency graph with stable relationship clusters, improved navigation, and better performance for large graphs.',
                    'zh-CN':
                        '新增重设计的依赖关系图，支持稳定的关系分组、改进的导航和大型关系图性能优化。',
                },
                {
                    'en-US':
                        'Added screenshot preview metadata and improved screenshot preview and editing workflows.',
                    'zh-CN': '新增截图预览元数据，并改进截图预览和编辑流程。',
                },
                {
                    'en-US':
                        'Added local persistence for armor preview selections in the skin editor.',
                    'zh-CN': '新增皮肤编辑器中盔甲预览选择的本地持久化。',
                },
                {
                    'en-US':
                        'Added structured crash-log analysis with selectable log files, LogAgent insights, and separate log and analysis views.',
                    'zh-CN':
                        '新增结构化崩溃日志分析，支持选择日志文件、查看 LogAgent 分析结果，以及分离的日志和分析视图。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Improved crash diagnostics by reusing in-flight uploads, separating local analysis from log sharing, and exposing launcher crash logs.',
                    'zh-CN':
                        '改进崩溃诊断，支持复用进行中的上传任务、分离本地分析与日志分享，并显示启动器崩溃日志。',
                },
                {
                    'en-US':
                        'Improved notification handling so dismissed notifications stay dismissed and empty notification centers remain hidden.',
                    'zh-CN':
                        '改进通知处理，确保已关闭的通知不会重新出现，并在通知为空时隐藏通知中心。',
                },
                {
                    'en-US':
                        'Improved content installation and updates by preventing database deadlocks, serializing database writes, and avoiding stale dependency or version metadata.',
                    'zh-CN':
                        '改进内容安装和更新流程，避免数据库死锁、串行化数据库写入，并防止使用过期的依赖或版本元数据。',
                },
                {
                    'en-US':
                        'Improved the overlay and tooltip systems with the new shared UI primitives and removed the remaining legacy floating-vue integration.',
                    'zh-CN':
                        '使用新的共享 UI 基础组件改进弹层和工具提示系统，并移除剩余的 floating-vue 集成。',
                },
                {
                    'en-US':
                        'Improved external-instance support across screenshots, assets, launch context, and CurseForge updates.',
                    'zh-CN': '改进外部实例在截图、资源、启动上下文和 CurseForge 更新中的支持。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed screenshots from external instances failing to open in Screenshot Center.',
                    'zh-CN': '修复外部实例截图无法在截图中心打开的问题。',
                },
                {
                    'en-US':
                        'Fixed external screenshot previews and isolated screenshot directory resolution.',
                    'zh-CN': '修复外部截图预览和隔离截图目录解析问题。',
                },
                {
                    'en-US': 'Fixed repeated infinite loading when searching on the Browse page.',
                    'zh-CN': '修复发现页搜索时反复无限加载的问题。',
                },
                {
                    'en-US':
                        'Fixed skin preview controls overflowing or escaping the preview bounds in small windows.',
                    'zh-CN': '修复小窗口中皮肤预览控件溢出或超出预览区域的问题。',
                },
                {
                    'en-US': 'Fixed external instance deletion not being idempotent.',
                    'zh-CN': '修复外部实例删除操作无法安全重复执行的问题。',
                },
                {
                    'en-US':
                        'Fixed CurseForge updates losing resolved metadata or loader versions, and incorrectly treating loader labels as game versions.',
                    'zh-CN':
                        '修复 CurseForge 更新丢失已解析元数据或加载器版本，以及错误地将加载器标签识别为游戏版本的问题。',
                },
                {
                    'en-US':
                        'Fixed install progress not including external assets and extraction progress not resetting correctly.',
                    'zh-CN': '修复安装进度未包含外部资源，以及进入解压阶段时进度未正确重置的问题。',
                },
                {
                    'en-US':
                        'Fixed online account selection not being restored after network interruptions.',
                    'zh-CN': '修复网络中断后在线账户选择状态未恢复的问题。',
                },
                {
                    'en-US':
                        'Fixed dependency graph fitting and selection behavior for selected relationships.',
                    'zh-CN': '修复依赖关系图针对选中关系的适配和选择行为。',
                },
                {
                    'en-US':
                        'Fixed popup menus opening in the wrong direction and several overlay positioning regressions.',
                    'zh-CN': '修复弹出菜单打开方向错误以及多个弹层定位回归问题。',
                },
                {
                    'en-US':
                        'Fixed screenshots from external instances failing to open in the Screenshot Center.',
                    'zh-CN': '修复外部实例的截图在截图中心无法打开的问题。',
                },
                {
                    'en-US':
                        'Tried to fix the issue of repeated infinite loading when searching on the browse page.',
                    'zh-CN': '尝试修复浏览页搜索时反复无限加载的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.9.7-beta.5',
        version: '1.9.7-beta.5',
        publishedAt: '2026-09-25',
        title: {
            'en-US': 'Axolotl Launcher 1.9.7-beta.5',
            'zh-CN': 'Axolotl Launcher 1.9.7-beta.5',
        },
        changes: {
            added: [
                {
                    'en-US': 'Added structured LogAgent insights to the Minecraft crash dialog.',
                    'zh-CN': 'Minecraft 崩溃对话框新增结构化 LogAgent 分析结果。',
                },
                {
                    'en-US':
                        'Added split views for crash logs and LogAgent analysis, with selectable log files and direct log sharing.',
                    'zh-CN':
                        '崩溃对话框新增崩溃日志与 LogAgent 分析分栏视图，支持选择日志文件并直接分享日志。',
                },
                {
                    'en-US':
                        'Added screenshot preview metadata and restored screenshot preview and editing actions.',
                    'zh-CN': '新增截图预览元数据，并恢复截图预览和编辑操作。',
                },
                {
                    'en-US':
                        'Added local persistence for armor preview selections in the skin editor.',
                    'zh-CN': '新增皮肤编辑器中盔甲预览选择的本地持久化。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Refactored the dependency graph with stable relationship clusters, canvas-rendered connections, improved layout bounds, and better large-graph performance.',
                    'zh-CN':
                        '重构依赖关系图，新增稳定的关系分组、画布连接线、更好的布局边界和大型关系图性能。',
                },
                {
                    'en-US':
                        'Crash diagnostics now load individual logs, reuse in-flight uploads, support structured remote analysis, and separate uploading from local analysis.',
                    'zh-CN':
                        '崩溃诊断现在支持单独加载日志、复用进行中的上传任务、结构化远程分析，并将日志上传与本地分析分离。',
                },
                {
                    'en-US':
                        'Improved notification state handling so dismissed notifications remain dismissed and notification updates are more reliable.',
                    'zh-CN':
                        '改进通知状态处理，确保已关闭的通知不再重新出现，并提升通知更新可靠性。',
                },
            ],
            fixed: [
                {
                    'en-US': 'Fixed a database deadlock in content management.',
                    'zh-CN': '修复内容管理中的数据库死锁问题。',
                },
                {
                    'en-US': 'Fixed CurseForge WebP project icons failing to load.',
                    'zh-CN': '修复 CurseForge 项目 WebP 图标无法加载的问题。',
                },
                {
                    'en-US':
                        'Fixed screenshot previews flashing, failing to restore actions, or resolving isolated screenshot directories incorrectly.',
                    'zh-CN':
                        '修复截图预览闪烁、预览和编辑操作未恢复，以及隔离实例截图目录解析错误的问题。',
                },
                {
                    'en-US': 'Fixed newly added offline accounts not being selected immediately.',
                    'zh-CN': '修复新添加的离线账户不会立即被选中的问题。',
                },
                {
                    'en-US':
                        'Fixed completed crash analysis state not being cleared when opening a new crash dialog.',
                    'zh-CN': '修复打开新的崩溃对话框时未清除已完成分析状态的问题。',
                },
                {
                    'en-US': 'Fixed the installer using an unwritable WebView2 data directory.',
                    'zh-CN': '修复安装器使用不可写 WebView2 数据目录的问题。',
                },
                {
                    'en-US':
                        'Fixed notification toasts and notification-center dismissal behavior.',
                    'zh-CN': '修复通知提示和通知中心关闭行为异常的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.9.7-beta.4',
        version: '1.9.7-beta.4',
        publishedAt: '2026-09-22',
        title: {
            'en-US': 'Axolotl Launcher 1.9.7-beta.4',
            'zh-CN': 'Axolotl Launcher 1.9.7-beta.4',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added instance groups with creation, deletion, drag-and-drop ordering, and batch management.',
                    'zh-CN': '新增实例分组，支持创建、删除、拖拽排序和批量管理。',
                },
                {
                    'en-US':
                        'Added a modern announcement center and removed hard-coded announcement handling.',
                    'zh-CN': '新增现代化公告中心，并移除硬编码的公告处理逻辑。',
                },
                {
                    'en-US': 'Added data pack synchronization for linked instances.',
                    'zh-CN': '新增关联实例的数据包同步功能。',
                },
                {
                    'en-US':
                        'Added synchronization for linked instance options, resource-pack selections, hotbars, command history, server lists, locales, screenshots, and content files.',
                    'zh-CN':
                        '新增关联实例的游戏选项、资源包选择、快捷栏、命令历史、服务器列表、语言、截图和内容文件同步。',
                },
                {
                    'en-US': 'Added status properties to schematic block replacement operations.',
                    'zh-CN': '为投影替换方块操作新增状态属性。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Improved content installation by combining project metadata lookup with dependency resolution to reduce redundant network requests.',
                    'zh-CN':
                        '优化内容安装流程，将项目元数据查询合并至依赖解析步骤，减少冗余网络请求。',
                },
                {
                    'en-US':
                        'Improved notification handling: empty notification centers are now hidden and notification updates are more efficient.',
                    'zh-CN': '优化通知处理：通知为空时自动隐藏通知中心，并提升通知更新效率。',
                },
                {
                    'en-US':
                        'Improved synchronization of linked instances by resolving content roots, retaining shared roots, and serializing root registration.',
                    'zh-CN':
                        '优化关联实例同步，通过解析内容根目录、保留共享根目录并串行化根目录注册来提升稳定性。',
                },
                {
                    'en-US':
                        'Improved system proxy propagation to Java processes and corrected authentication reachability checks when a Mojang mirror is configured.',
                    'zh-CN':
                        '改进系统代理参数向 Java 进程的传递，并修复配置 Mojang 镜像时认证可达性检测顺序错误的问题。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed linked instances retaining stale direct-link state or references to missing roots.',
                    'zh-CN': '修复关联实例残留过期直连状态或指向已不存在根目录的问题。',
                },
                {
                    'en-US':
                        'Fixed linked instance content, screenshots, backups, resource packs, options, server lists, hotbars, command history, and locales not being reconciled correctly.',
                    'zh-CN':
                        '修复关联实例的内容、截图、备份、资源包、游戏选项、服务器列表、快捷栏、命令历史和语言未正确同步的问题。',
                },
                {
                    'en-US':
                        'Fixed deleted instance backups and suspended pack files not being cleaned up.',
                    'zh-CN': '修复实例删除后的备份及暂停同步的整合包文件未被清理的问题。',
                },
                {
                    'en-US': 'Fixed database backup retention and backup mapping behavior.',
                    'zh-CN': '修复数据库备份保留策略和备份映射行为。',
                },
                {
                    'en-US':
                        'Fixed launching hooks using the wrong game directory for linked instances.',
                    'zh-CN': '修复关联实例启动钩子使用错误游戏目录的问题。',
                },
                {
                    'en-US':
                        'Fixed the default indentation and row stretching of pinned servers on the Home page.',
                    'zh-CN': '修复主页固定服务器列表默认缩进和条目拉伸异常的问题。',
                },
                {
                    'en-US':
                        'Fixed the Follow System Language button displaying with an incorrect size.',
                    'zh-CN': '修复跟随系统语言按钮尺寸异常的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.9.7-beta.4',
        version: '1.9.7-beta.4',
        publishedAt: '2026-09-20',
        title: {
            'en-US': 'Axolotl Launcher 1.9.7-beta.4',
            'zh-CN': 'Axolotl Launcher 1.9.7-beta.4',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added instance grouping: create, rename, delete, collapse/expand, and drag-and-drop reorder groups on the library page.',
                    'zh-CN':
                        '新增实例分组功能：支持在库页面创建、重命名、删除、折叠/展开分组，以及拖拽排序。',
                },
                {
                    'en-US':
                        'Added batch group management modal: select multiple instances at once to create a new group or add to an existing group.',
                    'zh-CN': '新增批量分组管理弹窗：一次选择多个实例，创建新分组或添加到已有分组。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Optimized content installation: reduced redundant network requests by bundling project metadata into the dependency resolution step.',
                    'zh-CN':
                        '优化内容安装流程：将项目元数据查询合并至依赖解析步骤，减少冗余网络请求。',
                },
                {
                    'en-US':
                        'Context menus on the library page now include pin/unpin and remove-from-group actions.',
                    'zh-CN': '库页面的右键菜单现在包含置顶/取消置顶和移出分组操作。',
                },
                {
                    'en-US':
                        'Group names can now be edited inline, with validation for empty and overly long names.',
                    'zh-CN': '分组名称现在支持内联编辑，并对空名称和过长名称进行校验。',
                },
            ],
            fixed: [
                {
                    'en-US': 'Fixed the system language toggle button having an incorrect size.',
                    'zh-CN': '修复跟随系统语言按钮大小异常',
                },
                {
                    'en-US':
                        'Fixed a missing reka-ui dependency that caused Vite import resolution failures on the library page.',
                    'zh-CN': '修复库页面因缺少 reka-ui 依赖导致 Vite 导入解析失败的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.9.7-beta.3',
        version: '1.9.7-beta.3',
        publishedAt: '2026-09-20',
        title: {
            'en-US': 'Axolotl Launcher 1.9.7-beta.3',
            'zh-CN': 'Axolotl Launcher 1.9.7-beta.3',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added instance backup management, including configurable backup repositories, exclusions, restore previews, background operations, recovery after restart, and task results in the action bar.',
                    'zh-CN':
                        '新增实例备份管理，支持配置备份仓库、排除规则、恢复预览、后台操作、重启后任务恢复，以及在操作栏中显示任务结果。',
                },
                {
                    'en-US':
                        'Added custom interface and monospace font selection using installed system fonts.',
                    'zh-CN': '新增界面字体和等宽字体自定义选择，支持读取已安装的系统字体。',
                },
                {
                    'en-US':
                        'Added Cleanroom loader support, including external-instance import recognition and mrpack export.',
                    'zh-CN': '新增 Cleanroom 加载器支持，包括外部实例导入识别和 mrpack 导出。',
                },
                {
                    'en-US':
                        'Added an Aliyun mirror for Maven Central libraries to improve library download availability.',
                    'zh-CN': '新增 Maven Central 库文件的阿里云镜像，提高库下载可用性。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Backup, restore, and repository-move operations now run in the background and remain protected while the launcher exits or moves its data directory.',
                    'zh-CN':
                        '备份、恢复和备份仓库迁移现在会在后台执行，并在启动器退出或移动数据目录时受到保护。',
                },
                {
                    'en-US':
                        'Improved the Discover page filter controls and content-page loading behavior.',
                    'zh-CN': '优化发现页筛选控件和内容页面加载体验。',
                },
                {
                    'en-US':
                        'Updated Nix packaging, Flake defaults, and Home Manager installation guidance.',
                    'zh-CN': '更新 Nix 打包、Flake 默认配置及 Home Manager 安装说明。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed local servers pinned to Home not being saved correctly and displaying with inconsistent row styling.',
                    'zh-CN':
                        '修复本地服务器固定到主页后未正确保存，以及主页列表行样式不一致的问题。',
                },
                {
                    'en-US':
                        'Fixed interrupted backup restores, concurrent backup operations, backup-repository migration, and downgrade checks.',
                    'zh-CN': '修复备份恢复中断、并发备份操作、备份仓库迁移以及降级检查相关问题。',
                },
                {
                    'en-US':
                        'Fixed Favorites navigation becoming unavailable after entering the page.',
                    'zh-CN': '修复进入收藏夹后无法切换路由的问题。',
                },
                {
                    'en-US': 'Fixed CurseForge GIF previews animating unexpectedly.',
                    'zh-CN': '修复 CurseForge GIF 预览意外播放动画的问题。',
                },
                {
                    'en-US': 'Fixed fullscreen logs leaving the right-side skin panel visible.',
                    'zh-CN': '修复日志全屏后右侧皮肤栏仍显示的问题。',
                },
                {
                    'en-US': 'Fixed armor leggings using an incorrect mirrored texture.',
                    'zh-CN': '修复盔甲护腿使用错误镜像纹理的问题。',
                },
                {
                    'en-US':
                        'Fixed font picker selections being lost when font-name casing differed.',
                    'zh-CN': '修复字体名称大小写不同导致字体选择丢失的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.9.7-beta.2',
        version: '1.9.7-beta.2',
        publishedAt: '2026-09-19',
        title: {
            'en-US': 'Axolotl Launcher 1.9.7-beta.2',
            'zh-CN': 'Axolotl Launcher 1.9.7-beta.2',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added persistent background jobs for content changes, including mod updates, with progress, cancellation, and localized status messages.',
                    'zh-CN':
                        '新增内容变更后台任务机制，支持 Mod 更新等操作的进度显示、取消与本地化状态信息。',
                },
                {
                    'en-US': 'Added an option to pin local servers to the Home page.',
                    'zh-CN': '新增将本地服务器固定到主页的功能。',
                },
                {
                    'en-US':
                        'Added custom icons for launcher shortcuts and support for sending launch shortcuts to the desktop.',
                    'zh-CN': '新增启动快捷方式的自定义图标，并支持将启动快捷方式发送到桌面。',
                },
                {
                    'en-US':
                        'Added an Experimental Features settings page with staged rollout controls.',
                    'zh-CN': '新增实验性功能设置页面，并支持灰度发布控制。',
                },
                {
                    'en-US': 'Added custom Minecraft window titles for individual instances.',
                    'zh-CN': '新增为单个实例自定义 Minecraft 窗口标题的功能。',
                },
                {
                    'en-US': 'Added an option to ignore SSL certificate errors when required.',
                    'zh-CN': '新增在必要时忽略 SSL 证书错误的选项。',
                },
                {
                    'en-US': 'Added armor and armor-trim rendering to the skin preview.',
                    'zh-CN': '皮肤预览新增盔甲和盔甲纹饰渲染。',
                },
                {
                    'en-US':
                        'Added controls to hide fixed navigation items and adjust the opacity of Home widgets and custom-background components.',
                    'zh-CN':
                        '新增隐藏固定导航项的控制，并支持调整主页组件和自定义背景组件的不透明度。',
                },
                {
                    'en-US':
                        'Added more URL scheme commands for opening launcher features from links.',
                    'zh-CN': '新增更多 URL Scheme 命令，可通过链接打开启动器功能。',
                },
                {
                    'en-US': 'Added support for running server hooks before a server starts.',
                    'zh-CN': '新增服务器启动前钩子支持。',
                },
                {
                    'en-US':
                        'Added Nix Flake, NixOS, and Home Manager support for building and installing Axolotl Launcher.',
                    'zh-CN':
                        '新增 Nix Flake、NixOS 和 Home Manager 支持，可用于构建和安装 Axolotl Launcher。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Improved app navigation and route-state retention so returning from Browse, content management, and upgrade flows preserves context more reliably.',
                    'zh-CN':
                        '改进应用导航和路由状态保留机制，返回发现页、内容管理页和实例升级流程时可更可靠地保留上下文。',
                },
                {
                    'en-US':
                        'Refined the launcher interface with improved top-bar behavior, headless UI component foundations, updated settings controls, and more consistent dialogs.',
                    'zh-CN':
                        '优化启动器界面，包括改进顶部栏行为、引入无头 UI 组件基础、更新设置控件，并统一对话框体验。',
                },
                {
                    'en-US':
                        'Improved build performance and release configuration, including more efficient frontend loading and Nix build caching.',
                    'zh-CN': '优化构建性能和发布配置，包括更高效的前端加载与 Nix 构建缓存。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed concurrent content updates becoming stuck, failing to submit, reporting incorrect phase progress, or not responding to cancellation.',
                    'zh-CN': '修复并发内容更新可能卡住、无法提交、阶段进度异常或无法取消的问题。',
                },
                {
                    'en-US':
                        'Fixed the taskbar using an instance icon instead of the launcher icon.',
                    'zh-CN': '修复任务栏错误使用实例图标而非启动器图标的问题。',
                },
                {
                    'en-US': 'Improved instance upgrade plan generation performance.',
                    'zh-CN': '优化实例升级方案的生成速度。',
                },
                {
                    'en-US':
                        'Fixed duplicate-content filtering being lost or remaining pinned after content refreshes.',
                    'zh-CN': '修复内容刷新后重复内容筛选条件丢失或持续固定的问题。',
                },
                {
                    'en-US':
                        'Fixed Home page pinned-server behavior and ignored stale responses from the local server list.',
                    'zh-CN': '修复主页已固定服务器的相关问题，并忽略过期的本地服务器列表响应。',
                },
                {
                    'en-US':
                        'Fixed issues adding additional accounts and refreshing Minecraft version lists without restarting the launcher.',
                    'zh-CN':
                        '修复无法添加更多账户，以及无需重启启动器即可刷新 Minecraft 版本列表的问题。',
                },
                {
                    'en-US':
                        'Fixed navigation cases that could prevent leaving the Discover and Browse pages.',
                    'zh-CN': '修复某些情况下无法离开发现页和浏览页的问题。',
                },
                {
                    'en-US':
                        'Fixed Screenshot Center performance, context-menu behavior, and missing instance screenshot IDs.',
                    'zh-CN': '修复截图中心的性能、右键菜单行为以及实例截图缺失 ID 的问题。',
                },
                {
                    'en-US':
                        'Fixed the instance-library search box being squeezed by filter controls.',
                    'zh-CN': '修复实例库搜索框被筛选控件挤占的问题。',
                },
                {
                    'en-US':
                        'Fixed rendering issues for transparent skins, armor corners, and left-arm armor.',
                    'zh-CN': '修复透明皮肤、盔甲边角和左臂盔甲的渲染问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.9.7-beta.1',
        version: '1.9.7-beta.1',
        publishedAt: '2026-09-15',
        title: {
            'en-US': 'Axolotl Launcher 1.9.7-beta.1',
            'zh-CN': 'Axolotl Launcher 1.9.7-beta.1',
        },
        changes: {
            added: [
                {
                    'en-US': 'Add screenshot center and cross-instances synchronization (Beta).',
                    'zh-CN': '添加截图中心和跨实例同步（Beta）。',
                },
            ],
            changed: [
                {
                    'en-US': 'Improved instance upgrade planning performance.',
                    'zh-CN': '提升实例升级计划的计算速度。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed the issue where the launcher would crash on startup due to ashpd.',
                    'zh-CN': '修复启动时因 ashpd 导致崩溃的问题。',
                },
                {
                    'en-US':
                        'Fixed disabled content incorrectly showing a warning that keeping its version may make the upgraded instance incompatible.',
                    'zh-CN':
                        '修复禁用当前内容后仍错误显示“保留此版本可能导致升级后的实例不兼容”告警的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.9.6',
        version: '1.9.6',
        publishedAt: '2026-09-15',
        title: {
            'en-US': 'Axolotl Launcher 1.9.6',
            'zh-CN': 'Axolotl Launcher 1.9.6',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added the ability to directly use the .minecraft folder as an instance manager (currently in beta, unexpected errors may occur).',
                    'zh-CN':
                        '新增可直接使用 .minecraft 文件夹作为实例管理（当前处于测试阶段，可能会有意想不到的错误）。',
                },
                {
                    'en-US': 'Custom instance startup timeout is now supported.',
                    'zh-CN': '现在支持自定义实例启动超时时间。',
                },
                {
                    'en-US': 'Now there is a new page specifically for displaying disabled mods.',
                    'zh-CN': '现在有了新的页面专门显示禁用的 Mod。',
                },
                {
                    'en-US': 'Add announcement system.',
                    'zh-CN': '添加公告系统。',
                },
                {
                    'en-US':
                        'Now pages such as the content page will render Minecraft color codes.',
                    'zh-CN': '现在内容页等页面会渲染 Minecraft 颜色代码。',
                },
                {
                    'en-US': "Now it can correctly identify the system's primary colors.",
                    'zh-CN': '现在可正确识别系统主要颜色。',
                },
                {
                    'en-US': 'The Forge server now supports input completion.',
                    'zh-CN': 'Forge 服务器现在有输入补全机制。',
                },
                {
                    'en-US': 'Minecraft can now launch in a maximized window on Windows.',
                    'zh-CN': 'Windows 平台现在可使 Minecraft 以最大化窗口的方式启动。',
                },
                {
                    'en-US':
                        'The launcher now uses modern oauth authentication for official account login, with the option to sign in through a browser or via the device code flow.',
                    'zh-CN':
                        '现在启动器执行正版登录时将使用现代 oauth 登录，并可选择在浏览器登录或使用设备代码流登录。',
                },
                {
                    'en-US': 'Supports hiding added mods on the content page.',
                    'zh-CN': '支持在内容页隐藏已添加的 Mod。',
                },
                {
                    'en-US': 'Minecraft can now launch in a maximized window on Windows.',
                    'zh-CN': 'Windows 平台现在可使 Minecraft 以最大化窗口的方式启动。',
                },
                {
                    'en-US': 'Added crash-log sharing with AI-assisted analysis and queue status.',
                    'zh-CN': '新增崩溃日志分享、AI 辅助分析和队列状态显示。',
                },
                {
                    'en-US':
                        'Added configurable launcher shortcuts for navigation, scrolling, and back-to-top.',
                    'zh-CN': '新增可配置的启动器导航、滚动和返回顶部快捷键。',
                },
                {
                    'en-US': 'Added build-specific launcher data directories.',
                    'zh-CN': '新增按构建版本隔离启动器数据目录。',
                },
                {
                    'en-US':
                        'Added copying guidelines and a license-guidelines link in About settings.',
                    'zh-CN': '在关于设置中新增版权使用指引及相关链接。',
                },
                {
                    'en-US':
                        'Added log-level retention, configurable levels, and export functionality.',
                    'zh-CN': '日志分级保留、可配置等级与导出功能区',
                },
                {
                    'en-US':
                        'Added concurrent batch downloads for multiple content items from the browse cart.',
                    'zh-CN': '新增浏览购物车中多个内容项目的并发批量下载。',
                },
                {
                    'en-US':
                        'Added SPA navigation for browse tabs with sticky toolbars, pagination controls, and go-to-page support.',
                    'zh-CN': '新增浏览页面标签的 SPA 导航、固定工具栏、分页控件和跳转页面功能。',
                },
                {
                    'en-US':
                        'Added unified loading skeletons, content-card fade-in effects, refresh masks, and empty states across browse pages.',
                    'zh-CN': '为浏览页面统一添加加载骨架屏、内容卡片淡入效果、刷新遮罩和空状态。',
                },
                {
                    'en-US': 'Added installed-state indicators to browse actions.',
                    'zh-CN': '为浏览页面操作按钮添加已安装状态提示。',
                },
                {
                    'en-US': 'Added the copying guidelines link back to About settings.',
                    'zh-CN': '在关于设置中重新添加版权使用指引链接。',
                },
            ],
            changed: [
                {
                    'en-US': 'Optimize the Easter egg game and adjust some mechanics.',
                    'zh-CN': '优化彩蛋游戏，修改部分机制。',
                },
                {
                    'en-US':
                        'Linux systems using apt will now be upgraded via deb packages instead of the built-in updater.',
                    'zh-CN':
                        '使用 apt 的 Linux 系统现在将通过 deb 包进行升级，而不是内置 updater。',
                },
                {
                    'en-US': 'Now telemetry no longer collects all error information.',
                    'zh-CN': '现在遥测不再收集所有错误信息。',
                },
                {
                    'en-US': 'Sync the latest LLM model list.',
                    'zh-CN': '同步最新 LLM 模型列表。',
                },
                {
                    'en-US': 'Greatly improve download performance.',
                    'zh-CN': '大幅提升下载性能（对的对的）。',
                },
                {
                    'en-US': 'Add close buttons to certain modal dialogs.',
                    'zh-CN': '为部分模态框添加关闭按钮。',
                },
                {
                    'en-US': 'Add the native context menu (Copy, Paste, etc.) to input fields.',
                    'zh-CN': '为输入框添加原生右键菜单（复制、粘贴等）。',
                },
                {
                    'en-US':
                        'Improved Modrinth, CurseForge, mrpack, and ZIP modpack downloads with pipelined downloads, verification, batched database writes, and in-memory live progress.',
                    'zh-CN':
                        '通过下载、校验与数据库写入流水线化、数据库批处理及内存实时进度，改进 Modrinth、CurseForge、mrpack 和 ZIP 整合包下载。',
                },
                {
                    'en-US':
                        'Refactored installation, upgrade, loader, recovery, cancellation, and database workflows for better reliability.',
                    'zh-CN': '重构安装、升级、加载器、恢复、取消和数据库流程，提升可靠性。',
                },
                {
                    'en-US':
                        'Improved database migration, downgrade, channel, startup, and native input handling.',
                    'zh-CN': '改进数据库迁移、降级、频道处理、启动流程和输入框原生编辑。',
                },
                {
                    'en-US':
                        'Refined settings navigation, language selection, search behavior, background drop handling, and onboarding presentation.',
                    'zh-CN': '优化设置导航、语言选择、搜索行为、背景拖放处理和新手引导展示。',
                },
                {
                    'en-US':
                        'Migrated frontend styling to shared design tokens for more consistent colors, spacing, and component appearance.',
                    'zh-CN': '将前端样式迁移至统一设计令牌，使颜色、间距和组件外观更加一致。',
                },
                {
                    'en-US':
                        'Improved browse loading performance by deferring data loading until route entry and stabilizing visual transitions.',
                    'zh-CN': '通过延迟至路由进入后加载数据并稳定视觉过渡，提升浏览页面加载体验。',
                },
                {
                    'en-US':
                        'Changed the default launcher log level to Info and normalized existing log-level settings.',
                    'zh-CN': '将启动器的默认日志等级调整为 Info，并统一迁移已有的日志等级设置。',
                },
                {
                    'en-US': 'Simplified the splash screen appearance by removing its glow effect.',
                    'zh-CN': '移除启动画面的发光效果，使其外观更加简洁。',
                },
            ],
            fixed: [
                {
                    'en-US': 'Fix the issue where DNS TTL was incorrectly refreshed.',
                    'zh-CN': '修复 DNS TTL 被错误刷新的问题。',
                },
                {
                    'en-US':
                        'Fix the incorrect failure handling mechanism when Minecraft Assets download fails.',
                    'zh-CN': '修复 Minecraft Assets 下载失败时错误的失败处理机制。',
                },
                {
                    'en-US': 'Fix the issue where the 1.16.5 Forge version cannot start.',
                    'zh-CN': '修复 1.16.5 Forge 版本无法启动的问题。',
                },
                {
                    'en-US':
                        "Fix the issue where the launcher cannot be invoked by running the launcher's main program in lightweight mode.",
                    'zh-CN': '修复轻量模式下无法通过运行启动器主程序的方式唤起启动器。',
                },
                {
                    'en-US':
                        'Fix the issue where the launcher could still launch automatically after the user unchecked "Launch when complete" during installation/update.',
                    'zh-CN':
                        '修复安装/更新启动器时，用户取消勾选“完成后启动”后仍可能出现自动启动的情况。',
                },
                {
                    'en-US':
                        'Fix the issue where searching for any text on the settings page causes the page to become blank.',
                    'zh-CN': '修复设置页面搜索任意文字使得页面变为空页面的问题。',
                },
                {
                    'en-US':
                        'Fix the issue where switching from the AI page to other pages in Settings causes the launcher to freeze.',
                    'zh-CN': '修复设置从 AI 页面切换到其他页面会导致启动器冻结的问题。',
                },
                {
                    'en-US':
                        'Fix the issue where the multi-select action box on the content page obscures the left and right action buttons.',
                    'zh-CN': '修复内容页多选操作框遮挡左右操作按钮的问题。',
                },
                {
                    'en-US': 'Fix the slow loading issue on the Explore content page.',
                    'zh-CN': '修复探索内容页面加载过慢的问题。',
                },
                {
                    'en-US':
                        'Fix the issue where the multiplayer game page played unnecessary extra animations.',
                    'zh-CN': '修复多人游戏页面播放额外的不需要的动画的问题。',
                },
                {
                    'en-US':
                        'Fixed download tasks showing stale progress, a cancel action, or an active-download shortcut.',
                    'zh-CN':
                        '修复了已完成的下载任务会显示过期进度、取消操作或活动下载快捷方式的问题。',
                },
                {
                    'en-US':
                        'Fixed an issue where some placeholder text could be selected with Ctrl+A.',
                    'zh-CN': '修复部分占位符文字可被 Ctrl+A 选中。',
                },
                {
                    'en-US': 'Fix memory leaks caused by Vue in some scenarios.',
                    'zh-CN': '修复部分 Vue 导致的内存泄漏问题。',
                },
                {
                    'en-US':
                        'Fix the issue where the handling and identification of .minecraft folder instances are inconsistent with industry standards.',
                    'zh-CN': '修复 .minecraft 文件夹实例处理与识别方式与行业规范不一致的问题。',
                },
                {
                    'en-US':
                        'Fixed the issue where the app would still launch automatically even when "Launch when completed" was not checked.',
                    'zh-CN': '修复未勾选“完成后启动”仍自动启动的问题。',
                },
                {
                    'en-US':
                        'Fixed a severe performance degradation issue when extracting and overwriting files.',
                    'zh-CN': '修复解压覆盖文件时的严重性能降级问题。',
                },
                {
                    'en-US':
                        'Fixed the issue where notifications in the notification center could not be completely cleared.',
                    'zh-CN': '修复通知中心中的通知无法彻底清除的问题。',
                },
                {
                    'en-US':
                        'Fix the issue where Minecraft-related files still display as "downloading" after the download has finished.',
                    'zh-CN': '修复 Minecraft 相关文件下载结束后仍显示正在下载的问题。',
                },
                {
                    'en-US':
                        'Fix the lag caused by individual real-time log messages being too long.',
                    'zh-CN': '修复实时日志单条消息过长导致的卡顿问题。',
                },
                {
                    'en-US':
                        'Mitigates application freezes caused by changing the resolution and DPI scaling.',
                    'zh-CN': '缓解修改分辨率与 DPI 缩放导致的应用冻结问题。',
                },
                {
                    'en-US':
                        'Fix the issue where returning to the module details page always redirects to the first page.',
                    'zh-CN': '修复返回模组详情页后总是跳转第一页的问题。',
                },
                {
                    'en-US':
                        'Fix an issue where mods and Minecraft were not downloaded simultaneously when installing ZIP-format modpacks.',
                    'zh-CN': '修复 zip 格式的整合包在安装时 Mod 与 Minecraft 不同步下载的问题。',
                },
                {
                    'en-US':
                        'Fix an issue where the skin preview does not update immediately after switching accounts.',
                    'zh-CN': '修复切换账户后皮肤预览不会立刻更新的问题。',
                },
                {
                    'en-US': 'Fixed the issue where the skin preview shadow styling was incorrect.',
                    'zh-CN': '修复皮肤预览阴影样式不正确的问题。',
                },
                {
                    'en-US':
                        'Fix an issue where low-version installations such as OptiFine 1.7.10 could not launch due to missing libraries.',
                    'zh-CN': '修复 1.7.10 Optifine 等低版本安装时缺少库导致无法启动的问题。',
                },
                {
                    'en-US': 'Fix incorrect behavior when importing instances.',
                    'zh-CN': '修复导入实例时的错误行为。',
                },
                {
                    'en-US':
                        'Fixed an issue in version 1.6.4 where resource files (languages and sounds) could not be loaded properly.',
                    'zh-CN': '修复了 1.6.4 版本无法正常加载资源文件（语言、声音）的问题。',
                },
                {
                    'en-US':
                        'Fixed an issue where content page tabs were displayed incorrectly when translation was enabled.',
                    'zh-CN': '修复了启用翻译时内容页选项卡显示不正确的问题。',
                },
                {
                    'en-US': 'Fixed logic issues related to loader handling.',
                    'zh-CN': '修复了与加载器处理相关的逻辑问题。',
                },
                {
                    'en-US':
                        'Fixed an issue where CurseForge modpacks did not use dual-progress downloads.',
                    'zh-CN': '修复了 Curseforge 整合包不使用双进度下载的问题。',
                },
                {
                    'en-US':
                        'Fixed an issue where clicking the sign-in prompt dialog that appears when launching a world without being signed in to any account caused an error.',
                    'zh-CN':
                        '修复了启动世界且未登录任何账户时弹出的提示登录对话框点击导致出错的问题。',
                },
                {
                    'en-US':
                        'Fixed an issue where installations using the Beta package initially incorrectly used the Release database.',
                    'zh-CN': '修复了使用首次 Beta 安装包安装却使用 Release 数据库的问题。',
                },
                {
                    'en-US':
                        'Fixed modpack download freezes, stale or regressing progress, ineffective cancellation, and leftover files after failed installs.',
                    'zh-CN':
                        '修复整合包下载卡顿、进度回退或过期、取消无效，以及安装失败后残留文件的问题。',
                },
                {
                    'en-US':
                        'Fixed CurseForge file selection, filename validation, dependency resolution, installation-context, and persistence errors.',
                    'zh-CN':
                        '修复 CurseForge 文件选择、文件名校验、依赖解析、安装上下文和持久化错误。',
                },
                {
                    'en-US':
                        'Fixed mrpack and ZIP materialization rollback, archive replacement recovery, Forge and low-version installs, and instance imports.',
                    'zh-CN':
                        '修复 mrpack 和 ZIP 物化回滚、归档替换恢复、Forge 与低版本安装及实例导入问题。',
                },
                {
                    'en-US':
                        'Fixed shortcut focus and defaults, skin preview updates, long real-time logs, display-scaling freezes, and launcher startup issues.',
                    'zh-CN':
                        '修复快捷键焦点与默认值、皮肤预览更新、实时日志过长、显示缩放冻结及启动器启动问题。',
                },
                {
                    'en-US': 'Fixed an incorrect license URL in the settings page.',
                    'zh-CN': '修复设置页面许可证链接错误的问题。',
                },
                {
                    'en-US':
                        'Fixed browse actions failing to reflect whether content was already installed.',
                    'zh-CN': '修复浏览页面操作按钮无法正确反映内容已安装状态的问题。',
                },
                {
                    'en-US':
                        'Fixed browse pagination and tab navigation causing unnecessary page remounts or stale content.',
                    'zh-CN': '修复浏览页面分页和标签导航导致不必要的页面重载或内容过期的问题。',
                },
                {
                    'en-US':
                        'Fixed browse skeleton layouts, refresh states, empty states, and chrome shadows displaying inconsistently.',
                    'zh-CN': '修复浏览页面骨架屏布局、刷新状态、空状态和界面阴影显示不一致的问题。',
                },
                {
                    'en-US':
                        'Fixed CurseForge map requests being sent when no API key was configured.',
                    'zh-CN': '修复未配置 API 密钥时仍请求 CurseForge 地图数据的问题。',
                },
                {
                    'en-US': 'Fixed frontend scripts invoking shell commands in an unsafe way.',
                    'zh-CN': '修复前端脚本以不安全方式调用 Shell 命令的问题。',
                },
                {
                    'en-US':
                        'Fixed periodic launcher freezes during high-speed downloads, including freezes that continued after navigating to another page.',
                    'zh-CN': '修复高速下载时启动器周期性卡顿，以及切换到其他页面后仍受影响的问题。',
                },
                {
                    'en-US':
                        'Fixed download speeds sometimes being reported higher than the actual transfer rate.',
                    'zh-CN': '修复下载速度有时高于实际传输速率的问题。',
                },
                {
                    'en-US':
                        'Fixed cancellation or failure of linked instance imports potentially deleting files from the original external instance.',
                    'zh-CN':
                        '修复取消或执行失败的链接实例导入可能删除原外部实例文件、造成数据丢失的问题。',
                },
                {
                    'en-US':
                        'Fixed imported and symlinked instances being incorrectly treated as direct-linked instances during synchronization, which could cause duplicate, modified, or removed instance records.',
                    'zh-CN':
                        '修复同步时错误地将导入实例和符号链接实例视为直连实例，可能导致实例记录被重复创建、修改或移除的问题。',
                },
                {
                    'en-US':
                        'Fixed an extra background section appearing beside the navigation tabs on the Browse page.',
                    'zh-CN': '修复发现页导航标签旁出现多余背景区块的问题。',
                },
                {
                    'en-US':
                        'Fixed the check icon being positioned incorrectly in the accent color settings.',
                    'zh-CN': '修复强调色设置中选中标记位置不正确的问题。',
                },
                {
                    'en-US':
                        'Fixed excessive reserved space around the bottom floating action bar.',
                    'zh-CN': '修复底部浮动操作栏自动避让时预留空白过大的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.9.5',
        version: '1.9.5',
        publishedAt: '2026-09-04',
        title: {
            'en-US': 'Axolotl Launcher 1.9.5',
            'zh-CN': 'Axolotl Launcher 1.9.5',
        },
        changes: {
            added: [
                {
                    'en-US': 'Added multi-update channel option.',
                    'zh-CN': '添加多更新渠道选项。',
                },
                {
                    'en-US': 'Add relevant instructions and tips about database isolation.',
                    'zh-CN': '添加数据库隔离的相关说明与提示。',
                },
                {
                    'en-US': 'Add a Beta badge to the beta software.',
                    'zh-CN': '为测试版软件添加 Beta 角标。',
                },
                {
                    'en-US':
                        'Added an option to select the main world biome height in the seed map.',
                    'zh-CN': '新增种子地图中选择主世界群系高度的选项。',
                },
                {
                    'en-US': 'Add a "Back to Top" button on the content page.',
                    'zh-CN': '在内容页添加“回到顶部”按钮。',
                },
                {
                    'en-US':
                        'Add a notification center to show hidden download progress and warnings.',
                    'zh-CN': '添加通知中心，展示隐藏的下载进度和警告。',
                },
                {
                    'en-US': 'Added option to hide to tray on app close (lightweight mode).',
                    'zh-CN': '现在可在关闭应用时选择隐藏到托盘（轻量模式）。',
                },
            ],
            changed: [
                {
                    'en-US': 'Improved the software update mechanism and logic.',
                    'zh-CN': '优化软件更新机制与逻辑。',
                },
                {
                    'en-US':
                        'Disable the corresponding buttons when database operations are unavailable.',
                    'zh-CN': '当数据库操作不可用时禁用相应按钮。',
                },
                {
                    'en-US': 'Include the Mod downloads in the download center display.',
                    'zh-CN': '在下载中心显示 Mod 下载。',
                },
                {
                    'en-US': 'Skin preview now uses a 3D-rendered outer layer.',
                    'zh-CN': '皮肤预览现在使用 3D 渲染外层。',
                },
                {
                    'en-US': 'Skin preview now has anti-aliased rendering.',
                    'zh-CN': '皮肤预览现在具有抗锯齿渲染。',
                },
                {
                    'en-US': 'Disable the translation button when translation is not ready.',
                    'zh-CN': '在翻译未就绪时禁用翻译按钮。',
                },
                {
                    'en-US': "Ctrl+F will no longer trigger the browser's built-in search box.",
                    'zh-CN': '现在 Ctrl+F 不会再呼出浏览器自带搜索框。',
                },
                {
                    'en-US':
                        'Pressing F12 will no longer open DevTools when developer mode is not enabled.',
                    'zh-CN': '现在当未启用开发者模式时按下 F12 不会再呼出 DevTools。',
                },
                {
                    'en-US':
                        'Server population info will now be displayed even when the server version is incompatible.',
                    'zh-CN': '现在即使服务器版本不兼容也会显示人数信息。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed the issue where updating within the software would not update the version number, causing a loop of automatic updates.',
                    'zh-CN': '修复了在软件内更新不会更新版本号导致循环自动更新的问题。',
                },
                {
                    'en-US':
                        'Fix the issue where update packages on the Windows platform might not send UAC requests when requiring privilege elevation.',
                    'zh-CN':
                        '修复 Windows 平台上更新包可能不会在需要权限提升时发出 UAC 请求的问题。',
                },
                {
                    'en-US':
                        'Fix a potential issue where forward slashes (/) may be incorrectly used on the Windows platform.',
                    'zh-CN': '修复 Windows 平台上可能错误地使用正斜杠（/）的问题。',
                },
                {
                    'en-US':
                        'Fixed the issue where not reusing the HTTP client caused slow download speeds.',
                    'zh-CN': '修复不会复用 HTTP 客户端导致下载速度过慢的问题。',
                },
                {
                    'en-US':
                        'Fix the issue where the global Mutex in RangeOutput causes slow download speeds.',
                    'zh-CN': '修复 RangeOutput 全局 Mutex 导致下载速度过慢的问题。',
                },
                {
                    'en-US':
                        'Fixed an issue where incorrectly using the official source could lead to slow download speeds.',
                    'zh-CN': '修复可能错误使用官方源导致下载速度过慢的问题。',
                },
                {
                    'en-US': 'Fix the issue where the settings page loads too slowly.',
                    'zh-CN': '修复设置页面载入速度过慢的问题。',
                },
                {
                    'en-US':
                        'Fixed the issue where the 1.16.5 Forge version failed to start due to a missing LWJGL library.',
                    'zh-CN': '修复 1.16.5 Forge 版本因缺少 LWJGL 库导致启动失败的问题。',
                },
                {
                    'en-US':
                        'Fix the distance issue on the seed map caused by floating point precision.',
                    'zh-CN': '修复种子地图因浮点数精度导致的距离问题。',
                },
                {
                    'en-US':
                        'Fix the issue where map tiles rendered by the seed map are inconsistent at different zoom levels.',
                    'zh-CN': '修复种子地图在不同缩放下渲染的地图图块不一致的问题。',
                },
                {
                    'en-US':
                        'Fix the issue where the spawn point marker on the seed map lacks focused highlighting.',
                    'zh-CN': '修复种子地图出生点标记无焦点突出显示的问题。',
                },
                {
                    'en-US':
                        'Fixed the issue where the seed map could not open the biome selector in fullscreen mode.',
                    'zh-CN': '修复种子地图在全屏状态下无法打开群系选择器的问题。',
                },
                {
                    'en-US':
                        'Fixed the issue where versions 1.13 ~ 1.18 could not start due to incorrectly obtaining LWJGL information.',
                    'zh-CN': '修复因错误获取 LWJGL 信息导致 1.13 ~ 1.18 版本无法启动的问题。',
                },
                {
                    'en-US':
                        'Fixed the issue where translation preference settings could not be saved.',
                    'zh-CN': '修复无法保存翻译偏好设置的问题。',
                },
                {
                    'en-US':
                        'Fix the issue where the settings page title loads out of sync with the main content.',
                    'zh-CN': '修复设置页标题与主内容不同步加载的问题。',
                },
                {
                    'en-US':
                        'Fix a performance issue where extra validation caused slower download speeds.',
                    'zh-CN': '修复因额外校验导致下载速度变慢的性能问题。',
                },
                {
                    'en-US':
                        'Fixed the issue of slow download speeds for additional files during import.',
                    'zh-CN': '修复导入时下载额外文件速度慢的问题。',
                },
                {
                    'en-US':
                        'Fixed the invalid path issue when importing instances using symbolic links.',
                    'zh-CN': '修复使用符号链接导入实例时的路径非法问题。',
                },
                {
                    'en-US':
                        'Fixed the issue where the same data packages from different worlds were accidentally marked as duplicates.',
                    'zh-CN': '修复将不同世界中的相同数据包被意外标记为重复的问题。',
                },
                {
                    'en-US':
                        'Fixed the issue where the top and legs conflicted in rendering during skin preview.',
                    'zh-CN': '修复皮肤预览上衣与腿部渲染冲突的问题。',
                },
                {
                    'en-US':
                        'Fixed the issue where the taskbar icon may not be centered on Windows platforms.',
                    'zh-CN': '修复在 Windows 平台上任务栏图标可能不居中的问题。',
                },
                {
                    'en-US':
                        'Fixed an error that occurred when editing instance contents while importing instances via hard links.',
                    'zh-CN': '修复使用符号链接导入实例时编辑实例内容出现错误的问题。',
                },
                {
                    'en-US': 'Fixed batch download adaptation issue for Minecraft Assets.',
                    'zh-CN': '修复 Minecraft Assets 批量下载无法自适应的问题。',
                },
                {
                    'en-US':
                        'Fixed race conditions and redundant downloads in Minecraft Assets temp files.',
                    'zh-CN': '修复 Minecraft Assets 临时文件异常竞争与重复下载的问题。',
                },
                {
                    'en-US': 'Fixed DNS cache not refreshing when DNS is unreachable.',
                    'zh-CN': '修复即使 DNS 不可达也不会刷新 DNS 缓存的问题。',
                },
                {
                    'en-US': 'Fixed fallback to re-download on local resource copy failure.',
                    'zh-CN': '修复本地资源复制失败而转为重新下载的问题。',
                },
                {
                    'en-US': 'Fixed "Back to Top" button obscuring bottom-right corner content.',
                    'zh-CN': '修复“返回顶部”按钮遮挡右下角内容的问题。',
                },
                {
                    'en-US': 'Fixed real-time logs disappearing when switching pages.',
                    'zh-CN': '修复切换页面导致实时日志丢失显示的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.9.4',
        version: '1.9.4',
        publishedAt: '2026-08-29',
        title: {
            'en-US': 'Axolotl Launcher 1.9.4',
            'zh-CN': 'Axolotl Launcher 1.9.4',
        },
        changes: {
            fixed: [
                {
                    'en-US': 'Fix the issue introduced in 1.9.2 where instances fail to start.',
                    'zh-CN': '修复从 1.9.2 引入的实例无法启动的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.9.2',
        version: '1.9.2',
        publishedAt: '2026-08-29',
        title: {
            'en-US': 'Axolotl Launcher 1.9.2',
            'zh-CN': 'Axolotl Launcher 1.9.2',
        },
        changes: {
            fixed: [
                {
                    'en-US':
                        'Fixed the Skin editor failing to open in macOS builds when its embedded editor resources were rejected with a 403 error.',
                    'zh-CN':
                        '修复 macOS 构建中皮肤编辑器的嵌入资源被 403 拒绝，导致无法打开的问题。',
                },
                {
                    'en-US':
                        'Fixed the path concatenation error when importing instances; the path is no longer constructed from the instance name.',
                    'zh-CN': '修复导入实例拼接路径错误，现在不再从实例名拼接路径。',
                },
                {
                    'en-US': 'Fix the cmd window appearing after launch.',
                    'zh-CN': '修复启动后显示cmd窗口。',
                },
                {
                    'en-US': 'Disable global text selection; keep only specific text selectable.',
                    'zh-CN': '全局文字禁止选择，仅保留部分文字可被选中。',
                },
                {
                    'en-US': 'Unify scrollbar position.',
                    'zh-CN': '统一滚动条位置',
                },
            ],
            added: [
                {
                    'en-US': 'Added an Easter egg to the About page! It might be hard to find~',
                    'zh-CN': '关于页面新增彩蛋！可能较难发现哦~',
                },
            ],
        },
    },
    {
        id: 'launcher-1.9.1',
        version: '1.9.1',
        publishedAt: '2026-08-27',
        title: {
            'en-US': 'Axolotl Launcher 1.9.1',
            'zh-CN': 'Axolotl Launcher 1.9.1',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added a modpack installation confirmation dialog for Modrinth and CurseForge, with version selection and a custom instance name.',
                    'zh-CN':
                        'Modrinth 与 CurseForge 整合包安装新增确认弹窗，可选择版本并自定义实例名称。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Modpack installation now shows existing installs and the collision-safe instance folder name before creating a separate instance.',
                    'zh-CN':
                        '安装整合包前现在会显示已有安装状态及避免重名冲突后的实例文件夹名称，并可创建独立实例。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed the Discover page source selection changing to CurseForge after browsing maps.',
                    'zh-CN': '修复浏览地图后“发现内容”页的来源选择被切换为 CurseForge 的问题。',
                },
                {
                    'en-US':
                        'Fixed the right sidebar remaining collapsed after leaving the Settings page.',
                    'zh-CN': '修复从设置页面返回其他页面后右侧边栏仍保持收起的问题。',
                },
                {
                    'en-US':
                        'Fixed CurseForge showing no content under Discover when no search query is entered — browsing CurseForge now loads content again.',
                    'zh-CN':
                        '修复发现内容页不输入搜索词时 CurseForge 空白无内容的问题，现在打开 CurseForge 来源即可正常浏览内容。',
                },
                {
                    'en-US':
                        'Fixed legacy Forge instances (such as Minecraft 1.6.4) failing to launch with a missing-library-path error, because the main artifacts of their native libraries are not published.',
                    'zh-CN':
                        '修复旧版 Forge 实例（如 Minecraft 1.6.4）因原生库主构件不存在而报“库文件缺失”无法启动的问题。',
                },
                {
                    'en-US':
                        'Fixed legacy Forge instances failing to launch because game arguments were passed twice (for example --gameDir), which legacy launch wrappers reject.',
                    'zh-CN':
                        '修复旧版 Forge 实例因启动参数重复传递（如 --gameDir 出现两次）而被旧版启动器拒绝启动的问题。',
                },
                {
                    'en-US':
                        'Native libraries are now verified and automatically restored before launch, fixing instances that failed to start with "lwjgl.dll not found" after their native libraries were missing or corrupted.',
                    'zh-CN':
                        '启动前现在会自动校验并恢复原生库，修复原生库缺失或损坏时实例报“找不到 lwjgl.dll”无法启动的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.9.0',
        version: '1.9.0',
        publishedAt: '2026-08-26',
        title: {
            'en-US': 'Axolotl Launcher 1.9.0',
            'zh-CN': 'Axolotl Launcher 1.9.0',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Dependencies in the install confirmation dialog can now be expanded inline to view their description and open the project page.',
                    'zh-CN': '确认安装弹窗中的依赖项支持展开查看简介，并可打开项目页面。',
                },
                {
                    'en-US':
                        'Added a dependency relationship graph to the Content tab for exploring installed content and its dependencies.',
                    'zh-CN': '内容页新增依赖关系图，可查看已安装内容及其依赖关系。',
                },
                {
                    'en-US':
                        'Added support for custom instance icons — when an icon file (icon.png/jpg/jpeg/webp) exists in the instance folder, it is now applied as the instance icon.',
                    'zh-CN': '当实例文件夹下有icon.png/jpg/jpeg/webp时 优先应用此图标。',
                },
                {
                    'en-US':
                        'When a search finds matches by automatically correcting the query, a hint now appears above the results — click the suggested search term to search with it directly.',
                    'zh-CN':
                        '当搜索未命中时，启动器会自动改写查询词重新搜索，并在结果上方显示提示；点击提示中的建议词可直接用它重新搜索。',
                },
                {
                    'en-US':
                        'Added a Skin editor tool to the Lab for creating and editing Minecraft player skins locally.',
                    'zh-CN': 'Lab 新增皮肤编辑工具，可本地创建和编辑 Minecraft 皮肤。',
                },
                {
                    'en-US':
                        'Lab tools can now be favorited: starred tools stay marked and are listed first, with new Favorited / Not favorited filters; favorites and the category filter are remembered between restarts.',
                    'zh-CN':
                        'Lab 工具页新增收藏功能：可收藏常用工具并置顶展示，支持按已收藏/未收藏筛选，收藏状态和分类筛选在重启后会保留。',
                },
                {
                    'en-US':
                        'Added a "Create skin" button to the top right of the Skin selector page that opens the Lab Skin editor tool.',
                    'zh-CN':
                        '皮肤选择器页面右上角新增「创建皮肤」按钮，点击可打开 Lab 的皮肤编辑器。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Opening the Settings page now automatically collapses the sidebar to give the settings panel more room.',
                    'zh-CN': '打开设置页面时自动收起侧边栏，为设置面板留出更多空间。',
                },
                {
                    'zh-CN': '自定义背景下实例内容页面悬停折叠项的ui透明度现在被调高。',
                    'en-US':
                        'Custom background now has higher opacity for hoverable folded items on instance content page.',
                },
                {
                    'en-US':
                        'Improved fuzzy search matching for mods and other content: queries typed without spaces or with hyphens (e.g. sodiumextra, example-mod) now find the right results on both Modrinth and CurseForge.',
                    'zh-CN':
                        '改进内容发现页的模糊搜索：无空格或带连字符的搜索词（如 sodiumextra、example-mod）现在能在 Modrinth 和 CurseForge 上找到正确结果。',
                },
                {
                    'en-US':
                        'Favorited content now shows a solid bookmark icon, making already-saved mods and other resources instantly recognizable next to hollow, not-yet-favorited items.',
                    'zh-CN':
                        '已收藏的资源现在显示实心书签图标，一眼即可看出已收藏，不再与空心图标的未收藏资源混淆。',
                },
                {
                    'en-US':
                        'Redesigned the Lab tools list: each tool is now shown as a card with its cover image, category tag, and an explicit Enter button.',
                    'zh-CN': 'Lab 工具列表改用卡片式布局，展示工具封面、分类标签和「进入」按钮。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed an issue where instances with version isolation disabled could not be imported correctly.',
                    'zh-CN': '修复未开启版本隔离的实例无法正常导入的问题。',
                },
                {
                    'en-US': 'Fixed an issue where modpack unlinking was not complete.',
                    'zh-CN': '修复了整合包解除关联不彻底的问题。',
                },
                {
                    'en-US':
                        'Fixed the instance upgrade page continuously showing Fabric versions as loading when Minecraft and Fabric were already up to date. (issue #415)',
                    'zh-CN':
                        '修复 Minecraft 和 Fabric 均已是最新版时，实例升级页面仍持续显示正在加载 Fabric 版本的问题。(issue #415)',
                },
                {
                    'en-US':
                        'Fixed the fullscreen toggle in the Schematic Workshop (button and F11) not taking effect — entering fullscreen now expands the 3D view to fill the screen, hides the surrounding interface, and leaves the exit-fullscreen button in place.',
                    'zh-CN':
                        '修复投影工坊全屏不生效的问题（按钮和 F11 均无效）：进入全屏后 3D 视图铺满屏幕并隐藏周边界面，原位置保留退出全屏按钮。',
                },
                {
                    'en-US':
                        'Fixed the post-update announcement not showing on Windows after the launcher updates — it now appears after the updated launcher relaunches.',
                    'zh-CN':
                        '修复 Windows 端更新启动器后不弹出更新公告的问题，更新并重启后现在会正常显示更新公告。',
                },
                {
                    'en-US':
                        'Fixed the issue of when clicking curseforge modpack title to enter modpack information page, the launcher will show Error loading project. (issue #405)',
                    'zh-CN':
                        '修复了点击 CurseForge 整合包标题进入整合包信息页时，启动器会显示Error loading project的问题。(issue #405)',
                },
                {
                    'zh-CN':
                        '实例名含非 ASCII 字符（™）导致启动崩溃InvalidPathException(issue #397)',
                    'en-US':
                        'Fixed the issue of instance name containing non-ASCII characters (™) causing the launcher to crash with InvalidPathException(issue #397)',
                },
                {
                    'en-US':
                        'Fixed the Downloads page layout when there are no tasks: the empty-state card now fills the available space instead of splitting the page between themed and transparent areas. (issue #239)',
                    'zh-CN':
                        '修复下载页无任务时的排版问题：空状态卡片现在会占满剩余空间，不再出现主题色与透明区域各半的割裂布局。(issue #239)',
                },
            ],
        },
    },
    {
        id: 'launcher-1.8.14',
        version: '1.8.14',
        publishedAt: '2026-08-25',
        title: {
            'en-US': 'Axolotl Launcher 1.8.14',
            'zh-CN': 'Axolotl Launcher 1.8.14',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added an instance core editor for managing loader components and custom core JAR files.',
                    'zh-CN': '新增实例核心编辑功能，可管理加载器组件和自定义核心 JAR 文件。',
                },
                {
                    'en-US':
                        'Added MCArchive as a content source for browsing and importing archived Minecraft releases.',
                    'zh-CN': '新增 MCArchive 内容源，支持浏览和导入 Minecraft 历史版本资源。',
                },
                {
                    'zh-CN': '添加实例一键升级功能',
                    'en-US': 'Added instance upgrade feature',
                },
                {
                    'en-US':
                        'Added CodeFlow as a sponsored AI provider in AI settings, including its official logo, a link to its website, and five built-in GPT-5.4 series models.',
                    'zh-CN':
                        'AI 设置中新增赞助商 CodeFlow，附带官方标识、官网入口及 5 个内置 GPT 系列模型。',
                },
                {
                    'en-US':
                        'Added a dedicated "Sponsored providers" section to the AI provider list, shown between the enabled and disabled providers.',
                    'zh-CN':
                        'AI 提供商列表新增「赞助的供应商」专区，位于已启用与未启用供应商之间。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Reworked the accent color picker layout: the color options always stay in a single row and adapt to the settings panel width, hiding their labels only when the row is too narrow to fit them.',
                    'zh-CN':
                        '优化强调色选择器布局：颜色选项始终单行排列并随面板宽度自适应，仅在空间放不下文字时才隐藏颜色名称。',
                },
            ],
            removed: [
                {
                    'en-US':
                        'Removed the preset palette from the custom accent color panel, keeping the hue slider, hex input, and light/dark theme previews.',
                    'zh-CN':
                        '移除了自定义强调色面板中的预设色板，仅保留色相滑块、十六进制输入和深浅主题预览。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed the AI provider settings layout so the model selector and the save/test provider buttons are no longer crowded together.',
                    'zh-CN':
                        '修复 AI 供应商设置页布局，模型选择器与「保存供应商」「测试供应商」按钮不再挤在一起。',
                },
                {
                    'en-US':
                        'Fixed the settings sidebar showing English text in some languages when its translations were pruned by the i18n cleanup.',
                    'zh-CN':
                        '修复设置左侧侧边栏在部分语言下误显示英文的问题，并防止翻译清理再次误删设置项翻译。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.8.12',
        version: '1.8.12',
        publishedAt: '2026-08-23',
        title: {
            'en-US': 'Axolotl Launcher 1.8.12',
            'zh-CN': 'Axolotl Launcher 1.8.12',
        },
        changes: {
            fixed: [
                {
                    'en-US': 'Urgently fix the NSIS installer package issue.',
                    'zh-CN': '紧急修复nsis安装包问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.8.11',
        version: '1.8.11',
        publishedAt: '2026-08-22',
        title: {
            'en-US': 'Axolotl Launcher 1.8.11',
            'zh-CN': 'Axolotl Launcher 1.8.11',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added server management: create, configure, start, stop, monitor, and manage files for local Minecraft servers.',
                    'zh-CN':
                        '新增服务器管理功能，可创建、配置、启动、停止、监控和管理本地 Minecraft 服务器文件。',
                },
                {
                    'en-US':
                        'Added Lightweight Mode, which can be enabled in Appearance settings or automatically activated while Minecraft is running to reduce launcher resource use.',
                    'zh-CN': '新增轻量模式，可在 Minecraft 运行时自动开启以降低启动器资源占用。',
                },
                {
                    'en-US':
                        'Added Lemwood Mirror as a download source, with automatic selection for visitors in mainland China.',
                    'zh-CN': '新增柠泽镜像下载源，并会为中国大陆访客自动选择。',
                },
                {
                    'en-US': 'Added duplicate-content detection before installing content.',
                    'zh-CN': '新增内容安装前的重复内容检测。',
                },
                {
                    'en-US':
                        "Added pinned Content tab views that remember each instance's sorting and filters between launcher restarts.",
                    'zh-CN': '内容页现可固定实例视图，在重启启动器后保留各实例的排序和筛选条件。',
                },
                {
                    'en-US': 'Added translation for titles and descriptions in project galleries.',
                    'zh-CN': '项目图库中的图片标题和说明现已支持翻译。',
                },
                {
                    'en-US':
                        'Added direct links to matching MC Mod wiki pages in the Content tab mod menu.',
                    'zh-CN': '内容页的模组菜单现可直接打开匹配的 MC 百科页面。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Redesigned Settings with clearer categories, search, and more consistent controls.',
                    'zh-CN': '重构设置界面，提供更清晰的分类、搜索和一致的操作控件。',
                },
                {
                    'en-US':
                        'Improved server setup with automatic Java selection, port-conflict detection, and a guided configuration flow.',
                    'zh-CN': '优化服务器创建流程，新增自动 Java 选择、端口冲突检测和引导式配置。',
                },
                {
                    'en-US':
                        'Improved Content tab sorting with file name options and clearer active filter indicators.',
                    'zh-CN': '优化内容页排序，新增文件名排序选项并明确显示生效中的筛选条件。',
                },
                {
                    'en-US':
                        'Project and version pages now return to the originating instance Content tab when opened from it.',
                    'zh-CN': '从内容页打开项目或版本页面后，现在会返回原来的实例内容页。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed server installation and management issues, including Fabric and Paper setup failures, terminal encoding, and server settings behavior.',
                    'zh-CN':
                        '修复服务器安装和管理中的问题，包括 Fabric 和 Paper 安装失败、终端编码及服务器设置行为。',
                },
                {
                    'en-US': 'Fixed mirror update manifests failing to serialize correctly.',
                    'zh-CN': '修复镜像更新清单无法正确序列化的问题。',
                },
                {
                    'en-US':
                        'Fixed the Discover project gallery sidebar covering images in the image viewer.',
                    'zh-CN': '修复发现内容的项目图库查看器中侧边栏遮挡图片的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.8.10',
        version: '1.8.10',
        publishedAt: '2026-08-22',
        title: {
            'en-US': 'Axolotl Launcher 1.8.10',
            'zh-CN': 'Axolotl Launcher 1.8.10',
        },
        changes: {
            added: [
                {
                    'en-US': 'Added a community survey entry on the About page.',
                    'zh-CN': '“关于”页面新增调查问卷入口。',
                },
                {
                    'en-US': 'Added new translating source —— DeepL.',
                    'zh-CN': '新增DeepL翻译。',
                },
                {
                    'en-US': 'Add support for importing without version isolation enabled.',
                    'zh-CN': '新增未开启版本隔离的导入支持。',
                },
            ],
            changed: [
                {
                    'en-US': 'The official QQ group is now 830619067.',
                    'zh-CN': '官方 QQ 群号变更为 737601250。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.8.9',
        version: '1.8.9',
        publishedAt: '2026-08-21',
        title: {
            'en-US': 'Axolotl Launcher 1.8.9',
            'zh-CN': 'Axolotl Launcher 1.8.9',
        },
        changes: {
            added: [
                {
                    'zh-CN': '增加文件 Studio',
                    'en-US': 'Added file Studio',
                },
            ],
            fixed: [
                {
                    'zh-CN': '修复添加了背景图的侧边栏无法正常跟随主题颜色并提供模糊效果的问题。',
                    'en-US':
                        'Fixed a bug where the sidebar with a background image was unable to follow the theme color and provide a blurry effect.',
                },
                {
                    'zh-CN': '修复部分情况下无法正常切换背景图片的问题',
                    'en-US':
                        'Fixed a bug where the background image could not be switched normally in some cases.',
                },
                {
                    'en-US':
                        'Fixed Forge-based Minecraft instances closing before startup when their loader metadata reused JVM options.',
                    'zh-CN':
                        '修复 Forge 实例的加载器元数据重复使用 JVM 参数时，会在启动前直接退出的问题。',
                },
                {
                    'en-US':
                        'Fixed early Minecraft startup failures sometimes leaving an empty launcher log instead of the error output.',
                    'zh-CN':
                        '修复 Minecraft 启动早期失败时启动器日志有时为空、未记录错误输出的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.8.8',
        version: '1.8.8',
        publishedAt: '2026-08-19',
        title: {
            'en-US': 'Axolotl Launcher 1.8.8',
            'zh-CN': 'Axolotl Launcher 1.8.8',
        },
        changes: {
            added: [
                {
                    'en-US': 'Added Favorites.',
                    'zh-CN': '新增收藏夹功能。',
                },
                {
                    'en-US':
                        'Added LiteLoader, legacy Fabric, and Cleanroom support for Minecraft 1.8.8.',
                    'zh-CN': '为 Minecraft 1.8.8 新增 LiteLoader、旧版 Fabric 和 Cleanroom 支持。',
                },
                {
                    'en-US': 'Added custom proxy config.',
                    'zh-CN': '现在支持为启动器配置自定义代理。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed when hovering links in browse page will trigger a flashing element behind the left nav bar.',
                    'zh-CN': '修复浏览页面悬停链接时会触发左侧导航栏后面的闪烁元素的问题。',
                },
                {
                    'en-US':
                        'Fixed unknown curseforge ID error when switching mods from curseforge source. (issue #320)',
                    'zh-CN':
                        '修复了从 CurseForge 源切换模组时提示未知 CurseForge ID 的错误。(issue #320)',
                },
                {
                    'en-US':
                        'Fixed prerequisite selection so each resolved dependency can be enabled or disabled independently.',
                    'zh-CN': '修复前置解析完成后无法独立启用或禁用前置的问题。',
                },
                {
                    'en-US':
                        'The icon picker will now use the icon of the loader by default when creating instance.',
                    'zh-CN': '当创建实例时，图标选择器现在会默认使用加载器的图标。',
                },
            ],
            changed: [
                {
                    'en-US': 'Header for instance mod install page is now blurred.',
                    'zh-CN': '实例的模组安装页面的标题栏现在会模糊。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.8.7',
        version: '1.8.7',
        publishedAt: '2026-08-19',
        title: {
            'en-US': 'Axolotl Launcher 1.8.7',
            'zh-CN': 'Axolotl Launcher 1.8.7',
        },
        changes: {
            changed: [
                {
                    'en-US':
                        'Discover now remembers filters separately for each content type, including manually unlocked instance filters.',
                    'zh-CN': '发现内容现在会按内容类型分别记住筛选条件，包括手动解除的实例筛选。',
                },
                {
                    'en-US': 'Moved JVM settings and memory allocation settings to Java Settings.',
                    'zh-CN': '将 JVM 设置和内存分配设置移动到 Java 设置。',
                },
                {
                    'en-US':
                        "Exporting a `.mrpack` now shows a completion notification with an action to open the exported file's folder.",
                    'zh-CN': '导出 `.mrpack` 完成后现在会显示通知，并可直接打开导出文件所在目录。',
                },
                {
                    'en-US':
                        'Refreshed buttons throughout Settings with clearer sizing, emphasis, and interaction feedback.',
                    'zh-CN': '更新设置页面中的按钮样式，使尺寸、操作层级和交互反馈更加清晰。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed explicitly selected and modpack-pinned files being rejected when CurseForge or Modrinth compatibility metadata did not match the instance.',
                    'zh-CN':
                        '修复明确选择或由整合包固定的文件会因 CurseForge 或 Modrinth 兼容性元数据与实例不匹配而被拒绝的问题。',
                },
                {
                    'en-US':
                        'Fixed modpack and server browsing being restricted by the default instance Minecraft version.',
                    'zh-CN': '修复浏览整合包和服务器时会被默认实例的 Minecraft 版本限制的问题。',
                },
                {
                    'en-US':
                        'Fixed overlapping server metadata and action buttons in compact and grid views on Discover.',
                    'zh-CN': '修复发现内容的紧凑和网格视图中服务器信息与操作按钮重叠的问题。',
                },
                {
                    'en-US': '',
                    'zh-CN': '修复XMCL下载引擎部分情况416的问题。',
                },
            ],
            added: [
                {
                    'en-US': '',
                    'zh-CN': '为存档编辑页面下方选项添加折叠，现在它们默认折叠，并在搜索时展开。',
                },
                {
                    'en-US': '',
                    'zh-CN': '为错误弹窗添加5行截断',
                },
                {
                    'en-US':
                        'Fixed IPv6 server addresses without ports and bracketed IPv6 addresses with custom ports failing to parse.',
                    'zh-CN':
                        '修复无端口 IPv6 地址以及带自定义端口的方括号 IPv6 地址无法解析的问题。',
                },
                {
                    'en-US':
                        'Fixed server status pings starting before the instance protocol version was available, which could show incorrect or failed results.',
                    'zh-CN':
                        '修复实例协议版本尚未就绪时便开始服务器状态检测，导致结果错误或检测失败的问题。',
                },
                {
                    'en-US':
                        'Fixed Hardcore worlds from Minecraft 26.1 and newer being identified as normal worlds.',
                    'zh-CN': '修复 Minecraft 26.1 及更高版本的极限模式世界被识别为普通世界的问题。',
                },
                {
                    'en-US':
                        'Fixed deep-link installs for projects whose slugs contain a `+` character.',
                    'zh-CN': '修复项目短标识中包含 `+` 字符时无法通过深层链接安装的问题。',
                },
                {
                    'en-US':
                        'Added an instance icon creator with transparent and gradient backgrounds, the original icon set, and a new collection of 3D icons.',
                    'zh-CN':
                        '新增实例图标生成器，支持透明与渐变背景、原版图标，以及一组新的 3D 图标。',
                },
                {
                    'en-US':
                        'Added start and end layer controls to the Schematic Workshop for viewing selected vertical sections of a build.',
                    'zh-CN': '投影工坊新增起始层和结束层控制，可查看建筑指定高度范围内的内容。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.8.6',
        version: '1.8.6',
        publishedAt: '2026-08-18',
        title: {
            'en-US': 'Axolotl Launcher 1.8.6',
            'zh-CN': 'Axolotl Launcher 1.8.6',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added a Storage page with visual disk-usage breakdowns, instance folder details, and symlink-aware reporting.',
                    'zh-CN': '新增存储页面，提供磁盘占用可视化、实例文件夹明细和符号链接占用说明。',
                },
                {
                    'en-US':
                        'Added Tianpao mirror routes for CurseForge CDN files, with official-source fallback when needed.',
                    'zh-CN':
                        '为 CurseForge CDN 文件新增 Tianpao 镜像线路，并在需要时回退到官方源。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Redesigned content downloads with a unified install cart, dependency preview, and duplicate protection across Modrinth and CurseForge.',
                    'zh-CN':
                        '重设计内容下载流程，统一安装购物车、前置预览和 Modrinth 与 CurseForge 跨来源重复安装防护。',
                },
                {
                    'en-US':
                        'Minecraft files now download in parallel, reducing wait times during instance creation and content installation.',
                    'zh-CN': 'Minecraft 文件现在支持并行下载，缩短创建实例和安装内容时的等待时间。',
                },
                {
                    'en-US':
                        'The right sidebar now remembers its expanded or collapsed state after the launcher restarts.',
                    'zh-CN': '右侧边栏现在会记住展开或收起状态，重启启动器后仍会保持。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed incompatible JVM garbage-collector arguments by verifying them against the installed Java runtime and falling back automatically.',
                    'zh-CN':
                        '修复 JVM 垃圾回收器参数不兼容的问题，现在会根据实际 Java 环境校验参数并自动回退。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.8.5',
        version: '1.8.5',
        publishedAt: '2026-08-18',
        title: {
            'en-US': 'Axolotl Launcher 1.8.5',
            'zh-CN': 'Axolotl Launcher 1.8.5',
        },
        changes: {
            fixed: [
                {
                    'en-US':
                        'Fix the issue where the NSIS installer does not exclude reparse points during uninstallation.',
                    'zh-CN': '修复 NSIS 程序在卸载时未排除重解析点的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.8.4',
        version: '1.8.4',
        publishedAt: '2026-08-18',
        title: {
            'en-US': 'Axolotl Launcher 1.8.4',
            'zh-CN': 'Axolotl Launcher 1.8.4',
        },
        changes: {
            fixed: [
                {
                    'en-US':
                        'Fixed CurseForge and Modrinth installs rejecting valid legacy mods when embedded loader metadata was missing or outdated.',
                    'zh-CN':
                        '修复 CurseForge 和 Modrinth 安装会因加载器元数据缺失或过时而拒绝有效旧版模组的问题。',
                },
                {
                    'en-US':
                        'Fixed modpack downloads randomly failing when a content refresh removed files that were still being installed.',
                    'zh-CN':
                        '修复下载整合包时，内容刷新误删仍在安装的文件并导致随机下载失败的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.8.3',
        version: '1.8.3',
        publishedAt: '2026-08-17',
        title: {
            'en-US': 'Axolotl Launcher 1.8.3',
            'zh-CN': 'Axolotl Launcher 1.8.3',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added built-in Terracotta update checks and one-click updates when multiplayer is not running.',
                    'zh-CN': '新增陶瓦联机内置更新检查，并可在服务停止时一键更新。',
                },
                {
                    'en-US':
                        'Added CurseForge map browsing and installation into existing instances, including recovery for maps that require a manual ZIP download.',
                    'zh-CN':
                        '新增 CurseForge 地图浏览与安装功能，可直接安装到已有实例，并支持需要手动下载 ZIP 的地图恢复流程。',
                },
                {
                    'en-US': 'Added custom grouping to the instance library selection toolbar',
                    'zh-CN': '为实例库的选择工具栏添加自定义分组功能',
                },
                {
                    'en-US':
                        'Added a compact list view to Discover, showing more projects while keeping metadata and install actions aligned.',
                    'zh-CN':
                        '发现内容新增紧凑列表视图，能在同一屏内显示更多项目并保持元数据与安装操作对齐。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Optimized the content page loading for large integration packs, opening now will perform lazy loading updates.',
                    'zh-CN': '优化大型整合包的内容页加载，打开现在会进行懒加载更新。',
                },
                {
                    'en-US':
                        'Batch enabling and disabling content now updates selected items together without repeatedly refreshing the entire list.',
                    'zh-CN': '批量启用或禁用内容现在会一次完成选中项更新，不再反复刷新整个列表。',
                },
                {
                    'en-US':
                        'Improved the right sidebar toggle with a slightly larger handle and smoother expand and collapse animation.',
                    'zh-CN': '优化右侧边栏切换按钮，增大手柄尺寸并使展开和收起动画更加平滑。',
                },
                {
                    'en-US':
                        'Added a Resources setting to control automatic downloads for CurseForge files with distribution restrictions. It is enabled by default and can be disabled to restore manual downloads.',
                    'zh-CN':
                        '资源设置新增 CurseForge 受限文件自动下载开关，默认开启；关闭后可恢复手动下载流程。',
                },
                {
                    'en-US':
                        'Discover now reopens the last content type you browsed, including mods, modpacks, resource packs, data packs, and shaders.',
                    'zh-CN':
                        '发现内容现在会记住上次浏览的内容类型，重启后仍会打开对应的模组、整合包、资源包、数据包或光影包。',
                },
                {
                    'en-US': 'The launcher now avoids localizing physical mod filenames',
                    'zh-CN': '启动器现在不会对模组文件名进行本地化',
                },
                {
                    'en-US':
                        'Improved mod prerequisite resolution to target the selected Minecraft and loader versions, resolve nested requirements, and clearly report anything that cannot be resolved.',
                    'zh-CN':
                        '优化模组前置解析：现在会严格匹配所选 Minecraft 与加载器版本，解析嵌套前置，并清晰列出无法解析的项目。',
                },
            ],
            removed: [
                {
                    'en-US': 'Removed group settings from the instance settings page.',
                    'zh-CN': '移除原有实例设置里面的分组设置。',
                },
                {
                    'en-US': 'Removed the deprecated legacy Modal component.',
                    'zh-CN': '移除已经废弃的旧 Modal 组件。',
                },
            ],
            fixed: [
                {
                    'en-US': 'Fixed popup panels blurring the title bar behind them.',
                    'zh-CN': '修复弹出面板的背景模糊把标题栏也模糊的问题。',
                },
                {
                    'en-US': 'Fixed popup panels closing when clicking outside them.',
                    'zh-CN': '修复点击面板外弹出面板就被关闭的问题。',
                },
                {
                    'en-US':
                        'Added delete instance functionality to the instance library selection toolbar.',
                    'zh-CN': '为实例库的选择工具栏加入删除实例功能。',
                },
                {
                    'en-US':
                        'Fixed CurseForge modpack metadata requests when opening the Content tab from cached content.',
                    'zh-CN': '修复从缓存打开内容页时仍会请求 CurseForge 整合包元数据的问题。',
                },
                {
                    'en-US':
                        'Fixed map browsing returning to shaders after restarting, and prevented downloaded maps from being duplicated in the regular content list.',
                    'zh-CN':
                        '修复重启后地图浏览会跳回光影的问题，并避免已下载地图在常规内容列表中重复显示。',
                },
                {
                    'en-US':
                        'Fixed installations on protected paths not requesting administrator permission when needed.',
                    'zh-CN': '修复在受保护路径安装时无法正确请求管理员权限的问题。',
                },
                {
                    'en-US': 'Canonicalized legacy Forge loader versions',
                    'zh-CN': '修复了旧版 Forge 加载器版本无法识别的问题',
                },
                {
                    'en-US':
                        'Fixed launcher updates installing to the previous directory after the launcher was moved.',
                    'zh-CN': '修复移动启动器目录后自动更新仍安装到旧目录的问题。',
                },
                {
                    'en-US':
                        'Fixed CurseForge installs into existing instances not passing the instance target to dependency resolution, which could select an incompatible prerequisite version.',
                    'zh-CN':
                        '修复向已有实例安装 CurseForge 内容时未将实例目标传给前置解析，可能选中不兼容前置版本的问题。',
                },
                {
                    'en-US':
                        'Fixed CurseForge prerequisite previews showing internal project IDs instead of project names for optional and unavailable prerequisites.',
                    'zh-CN':
                        '修复 CurseForge 前置预览会为可选或不可用前置显示内部项目 ID，而非项目名称的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.8.2',
        version: '1.8.2',
        publishedAt: '2026-08-16',
        title: {
            'en-US': 'Axolotl Launcher 1.8.2',
            'zh-CN': 'Axolotl Launcher 1.8.2',
        },
        changes: {
            fixed: [
                {
                    'en-US': 'Fixed some forge artifacts cannot be downloaded',
                    'zh-CN': '修复了部分 forge 资源无法下载的问题',
                },
                {
                    'en-US':
                        'Added prefix icon to the version display below the instance page title',
                    'zh-CN': '给实例页面标题下方的版本显示添加了前缀图标',
                },
                {
                    'en-US':
                        'Fixed discover page card tags not hiding the loader tag when entering from instance install content',
                    'zh-CN': '修复了内容发现页卡片标签从实例安装内容进入时不隐藏加载器标签的问题',
                },
            ],
        },
    },
    {
        id: 'launcher-1.8.1',
        version: '1.8.1',
        publishedAt: '2026-08-16',
        title: {
            'en-US': 'Axolotl Launcher 1.8.1',
            'zh-CN': 'Axolotl Launcher 1.8.1',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Discover now remembers the last selected content source (Modrinth, CurseForge, or all sources), reopening on the previously used platform instead of resetting.',
                    'zh-CN':
                        '“发现内容”板块现在会记住上次选择的模组来源（Modrinth、CurseForge 或所有来源），再次打开时恢复上次使用的平台，不再重置为所有来源。',
                },
                {
                    'en-US':
                        'Screenshots in the instance screenshots page now load through optimized thumbnails, so large screenshot libraries open faster and use less memory.',
                    'zh-CN':
                        '实例截图页现在会加载优化后的缩略图，截图较多时打开更快、占用内存更低。',
                },
                {
                    'en-US':
                        'CurseForge install previews now flag dependency versions that may not match the target instance, so incompatible fallback selections are visible before installing.',
                    'zh-CN':
                        'CurseForge 安装预览现在会标记可能与目标实例版本不匹配的依赖版本，在安装前即可看到不兼容的兜底选择。',
                },
                {
                    'en-US':
                        'Added a gallery layout to the Discover page for browsing content with visual thumbnails.',
                    'zh-CN': '发现内容页新增画廊布局，支持以缩略图形式浏览内容。',
                },
                {
                    'en-US':
                        'Introduced a new download engine and rewrote the old download engine, which should greatly resolve download issues.',
                    'zh-CN':
                        '引入新的下载引擎和重写旧的下载引擎，现在下载问题应该得到很大程度上解决。',
                },
            ],
            changed: [
                {
                    'en-US': 'Optimized the category menu in settings.',
                    'zh-CN': '优化了设置中的分类菜单。',
                },
                {
                    'en-US': 'Redesigned the "About" page.',
                    'zh-CN': '重新设计了“关于”页面。',
                },
                {
                    'en-US': 'Optimized dependency-related handling logic.',
                    'zh-CN': '优化依赖相关处理逻辑。',
                },
                {
                    'en-US':
                        'CurseForge managed modpack version switching now runs as a tracked download task like Modrinth updates, with real progress, success and failure notifications, and automatic resume after manually downloaded files are imported.',
                    'zh-CN':
                        'CurseForge 整合包切换版本现在会像 Modrinth 更新一样作为可跟踪的下载任务运行，显示真实进度与成功/失败通知，并可在手动下载的文件补齐后自动继续。',
                },
                {
                    'en-US':
                        'Switched Fabric, Forge, NeoForge, and Quilt version metadata to official sources with Modrinth fallback, providing more complete and up-to-date loader version lists.',
                    'zh-CN':
                        'Fabric、Forge、NeoForge 和 Quilt 的版本元数据现优先从官方源获取，并在必要时回退至 Modrinth，提供更完整、更及时的加载器版本列表。',
                },
                {
                    'en-US':
                        'Improved loader version compatibility across instance creation, settings, repair, offline launch, and imported instances, preserving exact loader versions and preventing unintended fallback to newer releases.',
                    'zh-CN':
                        '改进了实例创建、设置、修复、离线启动和实例导入中的加载器版本兼容性，保留精确的加载器版本，并避免意外回退到更新版本。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed CurseForge modpack version switching appearing to do nothing after confirmation; errors are now reported and the switch is tracked in the download manager.',
                    'zh-CN':
                        '修复 CurseForge 整合包确认切换版本后看起来毫无反应的问题；现在会显示错误信息，并在下载管理器中跟踪切换进度。',
                },
                {
                    'en-US':
                        'Fixed CurseForge modpack update progress staying stuck while the launcher calibrated the pack before downloading.',
                    'zh-CN': '修复 CurseForge 整合包更新在下载前校准阶段进度一直不动的问题。',
                },
                {
                    'en-US':
                        'Fixed CurseForge modpack version lists only showing the latest 50 files; all published versions now appear and the currently installed version is always included.',
                    'zh-CN':
                        '修复 CurseForge 整合包版本列表只显示最新 50 个文件的问题；现在会显示全部已发布版本，并始终包含当前安装的版本。',
                },
                {
                    'en-US':
                        'Fixed modal close buttons shifting out of place in merged-header dialogs.',
                    'zh-CN': '修复合并式标题栏弹窗中关闭按钮位置偏移的问题。',
                },
                {
                    'en-US':
                        'Fixed day buttons in the home page calendar widget being partially obscured by overlapping elements.',
                    'zh-CN': '修复主页日历组件内天数按钮会被遮挡的问题。',
                },
                {
                    'en-US':
                        'Fixed truncated titles faintly visible in the Discover page, improving text clipping and layout boundaries.',
                    'zh-CN': '修复发现内容页隐约能看到截断的标题的问题，优化了文本裁剪和布局边界。',
                },
                {
                    'en-US':
                        'Fixed loader tags not displaying on the Discover page, so mod loader labels now appear correctly.',
                    'zh-CN':
                        '修复发现内容页不显示加载器标签的问题，现在模组加载器标签可以正常显示。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.8.0',
        version: '1.8.0',
        publishedAt: '2026-08-15',
        title: {
            'en-US': 'Axolotl Launcher 1.8.0',
            'zh-CN': 'Axolotl Launcher 1.8.0',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added logshare.cn log sharing and AI log analysis features, and optimized the log viewer page.',
                    'zh-CN': '新增logshare.cn的日志分享和AI日志分析功能，优化了日志查看器页面。',
                },
                {
                    'en-US':
                        'Added automatic recovery for interrupted CurseForge manual-download installations, allowing incomplete modpack installs to safely continue after restarting the launcher.',
                    'zh-CN':
                        '新增 CurseForge 手动下载安装任务的自动恢复机制，启动器重启后也能安全恢复并继续未完成的整合包安装。',
                },
                {
                    'en-US':
                        'Added instance content filtering, allowing users to filter instance content by type, source, and other metadata.',
                    'zh-CN': '新增实例内容筛选功能。',
                },
                {
                    'en-US': 'Added data pack management features.',
                    'zh-CN': '新增数据包管理功能。',
                },
                {
                    'en-US':
                        'Datapacks exported from the recipe generator now have descriptions and icons.',
                    'zh-CN': '数据包配方生成器导出的数据包现在有了描述和图标。',
                },
                {
                    'en-US': 'Added telemetry features.',
                    'zh-CN': '新增遥测功能',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Changed the sidebar collapse method and optimized the sidebar collapse and expand interaction.',
                    'zh-CN': '修改侧边栏折叠方式，优化了侧边栏的收起展开交互。',
                },
                {
                    'en-US':
                        'Removed duplicate options in the content interface, such as the delete button.',
                    'zh-CN': '移除内容界面部分重复的选项，例如删除按钮。',
                },
                {
                    'en-US':
                        'Added a delete button to the schematic management interface and moved the edit button to a more organized position.',
                    'zh-CN': '为投影管理增加删除按钮，移动编辑按钮到整齐的位置。',
                },
                {
                    'en-US':
                        'Improved the CurseForge missing-file recovery workflow. Manual imports, monitored-folder imports, and the missing-files dialog now use the latest pending state to stay synchronized.',
                    'zh-CN':
                        '优化 CurseForge 缺失文件补全流程，手动导入、监听文件夹自动导入与缺失文件窗口现在会基于最新待处理状态保持同步。',
                },
                {
                    'en-US':
                        'Improved matching for browser-downloaded CurseForge files, including localized file names with title prefixes while retaining strict file verification.',
                    'zh-CN':
                        '优化浏览器下载的 CurseForge 文件识别，现在支持带有本地化标题前缀的文件名，同时仍保持严格的文件校验。',
                },
                {
                    'en-US':
                        'Strengthened CurseForge manual-file verification and import handling to better tolerate concurrent automatic and manual imports without duplicating or incorrectly accepting files.',
                    'zh-CN':
                        '加强 CurseForge 手动文件的校验与导入处理，在自动导入与手动导入同时发生时也能更可靠地避免重复导入或错误接受文件。',
                },
                {
                    'en-US':
                        'Improved the recent projects widget layout: added 3x1 and 3x2 sizes, and hid game mode labels and the metadata separator dot in the 2x1 and 2x2 sizes.',
                    'zh-CN':
                        '改进“从最近的项目开始”组件布局：新增 3x1 和 3x2 尺寸，并在 2x1 和 2x2 尺寸下隐藏游戏模式及分隔小圆点。',
                },
                {
                    'zh-CN': '补齐了部分本地化翻译',
                    'en-US': 'Completed some localizations',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed cases where an already imported CurseForge file could still be reported as not pending or shown as a verification failure because of stale recovery state.',
                    'zh-CN':
                        '修复 CurseForge 文件已经成功导入后，因恢复状态过期仍提示“文件不在待处理列表中”或错误显示为校验失败的问题。',
                },
                {
                    'en-US':
                        'Fixed the color picker timing issue in the Gradient Text Generator in the Labs section.',
                    'zh-CN': '修复实验室中“渐变文字生成器”的取色器取色时机问题。',
                },
                {
                    'en-US':
                        'Fixed stale missing-file records reappearing after refreshing or reopening the missing-content workflow.',
                    'zh-CN':
                        '修复刷新或重新打开缺失内容补全流程后，已经处理完成的缺失文件记录可能再次出现的问题。',
                },
                {
                    'en-US':
                        'Fixed ordinary content installations incorrectly marking an unfinished modpack instance as fully installed while the original installation was still waiting for missing files.',
                    'zh-CN':
                        '修复整合包仍在等待缺失文件时，单独安装其他内容可能错误地将整个实例标记为安装完成的问题。',
                },
                {
                    'en-US':
                        'Fixed install progress leaking between different installation phases, which could cause downloaded bytes from an earlier stage to appear in a later stage.',
                    'zh-CN':
                        '修复不同安装阶段之间的进度数据串用问题，避免上一阶段的已下载大小被错误带入后续阶段。',
                },
                {
                    'en-US':
                        'Fixed the download page showing historical download totals as current progress during non-download phases such as resolving the mod loader.',
                    'zh-CN':
                        '修复下载页面在解析加载器等非下载阶段仍将历史下载统计显示为当前进度的问题。',
                },
                {
                    'en-US':
                        'Fixed incorrect download progress displays where the downloaded size could temporarily exceed the total size after skipping or recovering missing content.',
                    'zh-CN':
                        '修复跳过或补全缺失内容后，下载进度可能短暂出现“已下载大小大于总大小”的异常显示。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.7.7',
        version: '1.7.7',
        publishedAt: '2026-08-14',
        title: {
            'en-US': 'Axolotl Launcher 1.7.7',
            'zh-CN': 'Axolotl Launcher 1.7.7',
        },
        changes: {
            added: [
                {
                    'en-US': 'Emergency fix for DB migration crash.',
                    'zh-CN': '紧急修复DB migration崩溃。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.7.6',
        version: '1.7.6',
        publishedAt: '2026-08-14',
        title: {
            'en-US': 'Axolotl Launcher 1.7.6',
            'zh-CN': 'Axolotl Launcher 1.7.6',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added a preferred IP solution for domestic use of Google Translate, now Google Translate can be used in domestic network environments.',
                    'zh-CN':
                        '为Google翻译的国内使用提供了优选IP方案，现在可以在国内网络环境使用Google翻译了。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.7.5',
        version: '1.7.5',
        publishedAt: '2026-08-13',
        title: {
            'en-US': 'Axolotl Launcher 1.7.5',
            'zh-CN': 'Axolotl Launcher 1.7.5',
        },
        changes: {
            fixed: [
                {
                    'en-US':
                        'Fixed unpredictable account ordering when multiple accounts share the same name and login type.',
                    'zh-CN': '修复了多个同名同类型账号顺序不固定的问题。',
                },
                {
                    'en-US':
                        'Fixed the issue of CurseForge modpacks not showing updates after the latest version was published.',
                    'zh-CN': '修复CurseForge整合包错误显示更新的问题。',
                },
                {
                    'en-US': 'Fixed the issue of CurseForge resources failing to parse correctly.',
                    'zh-CN': '修复CurseForge资源解析错误问题。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Improved the readability of the duplicate custom UUID error message in the offline account dialog.',
                    'zh-CN': '优化了离线账户弹窗中重复自定义 UUID 的错误提示可读性。',
                },
                {
                    'en-US':
                        'Optimized the filtering function of the instance interface content section, now allowing multiple filter conditions to be selected by holding down ctrl.',
                    'zh-CN': '优化实例界面内容板块的筛选功能，现在按住ctrl可多选筛选条件。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.7.4',
        version: '1.7.4',
        publishedAt: '2026-08-12',
        title: {
            'en-US': 'Axolotl Launcher 1.7.4',
            'zh-CN': 'Axolotl Launcher 1.7.4',
        },
        changes: {
            changed: [
                {
                    'en-US': 'Changed the implementation of automatic switching of instance icons.',
                    'zh-CN': '更改了自动切换实例图标的实现方式。',
                },
                {
                    'en-US': 'Refactored the interface for importing instances.',
                    'zh-CN': '全新的导入实例的界面，可以自定义更多选项',
                },
                {
                    'en-US':
                        'Further optimized the download strategy and process to reduce the probability of download failures.',
                    'zh-CN': '进一步优化下载策略与流程。',
                },
                {
                    'en-US':
                        'Optimized the recipe generator page, changing the list to lazy loading to improve performance.',
                    'zh-CN': '优化配方生成器页面，列表改为懒加载，提升性能。',
                },
            ],
            added: [
                {
                    'en-US':
                        'Added RedStone multiplayer for creating rooms that friends can join directly.',
                    'zh-CN': '新增了红石联机，可以让你的好友直接加入你的房间。',
                },
                {
                    'en-US': 'Added a settings for enabling/disabling page transitions.',
                    'zh-CN': '新增启动器设置项, 可开启/关闭页面切换动画。',
                },
                {
                    'en-US':
                        'Added detailed Multiplayer diagnostics and exportable error reports for troubleshooting connection failures.',
                    'zh-CN': '联机页面新增详细诊断日志与错误报告导出, 便于排查连接失败。',
                },
                {
                    'en-US':
                        'Added a setting for configuring the Mojang authentication service mirror for all possible locations.',
                    'zh-CN': '为所有可能的地方配置了Mojang service换源设置。',
                },
                {
                    'en-US': 'Added support for automatic import of datapacks.',
                    'zh-CN': '添加对数据包的自动导入支持。',
                },
                {
                    'en-US':
                        'Added a mechanism to reuse existing resources when importing external instances, now avoiding some duplicate downloads.',
                    'zh-CN': '添加了在导入外部实例时复用已有资源的机制，现在避免一部分重复下载。',
                },
                {
                    'en-US':
                        'Added a targeted project-cache repair and retry action for recoverable CurseForge metadata cache failures.',
                    'zh-CN': '为可恢复的 CurseForge 项目元数据缓存故障新增定向清理缓存并重试操作。',
                },
                {
                    'en-US': 'Added custom public node configuration for Terracotta multiplayer.',
                    'zh-CN': '新增陶瓦联机自定义公共节点配置。',
                },
                {
                    'en-US':
                        'Now the launcher allows users to skip missing files when importing, and import later.',
                    'zh-CN': '现在允许用户在遇到缺失文件时选择跳过，后续再导入。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed corrupted launcher databases repeatedly showing errors when opening instance content; Axolotl now restores the latest verified backup while preserving the damaged database files.',
                    'zh-CN':
                        '修复启动器数据库损坏后，打开实例内容页会反复报错的问题；现在会从最新且校验正常的备份恢复，并保留损坏的数据库文件。',
                },
                {
                    'en-US':
                        'Fixed external Minecraft instance imports occasionally failing with an "i/o error" when duplicate native libraries were extracted concurrently.',
                    'zh-CN':
                        '修复同时导入外部 Minecraft 实例时，重复原生库并发解压可能导致“i/o error”并使导入失败的问题。',
                },
                {
                    'en-US':
                        'Refactored the recognition logic when importing resources, fixing the issue of incorrect root directories when importing nested resources.',
                    'zh-CN': '重构了导入资源时的识别逻辑，修复了导入资源嵌套时根目录错误的问题。',
                },
                {
                    'en-US': 'Fixed the laggy transition animation.',
                    'zh-CN': '优化了页面切换动画的卡顿问题。',
                },
                {
                    'en-US': 'Fixed the issue of the loading bar not extending to full screen.',
                    'zh-CN': '修复了加载条未能延伸至全屏的问题。',
                },
                {
                    'en-US':
                        'Fixed launch being incorrectly blocked when the custom Java did not match the recommended version; the user-selected Java is now used, with fallback to a compatible runtime when the recommended one is missing.',
                    'zh-CN':
                        '修复自定义 Java 与推荐版本不一致时误阻止启动的问题，现优先使用用户指定 Java，缺失推荐版本时回退至兼容版本。',
                },
                {
                    'en-US':
                        'Fixed the issue of the launcher not being able to start when the system language is set to Chinese.',
                    'zh-CN':
                        '针对Github Copilot auto模型做了特殊处理, 现在Github Copilot 免费套餐也可以使用Auto模型。',
                },
                {
                    'en-US':
                        'Fixed the issue of the launcher triggering page transitions when switching tabs within a page.',
                    'zh-CN': '修复在页面内切换标签分类时, 启动器会错误触发页面切换动画的问题。',
                },
                {
                    'en-US':
                        'Fixed project platform and tag links not returning to Discover Content with the matching filter applied.',
                    'zh-CN':
                        '修复项目详情页的平台与标签链接无法返回发现内容页并应用对应筛选的问题。',
                },
                {
                    'en-US':
                        'Fixed invalid Multiplayer room codes showing raw internal errors instead of a localized format hint.',
                    'zh-CN':
                        '修复联机房间码格式错误时显示内部原始报错的问题, 现改为本地化格式提示。',
                },
                {
                    'en-US':
                        'en-US locales modification to avoid translation overflow in buttons. (issue #212)',
                    'zh-CN': '修复了按钮中的英语翻译过长导致按钮文案溢出的问题。(issue #212)',
                },
                {
                    'en-US': 'Removed the weird padding of home layout switch (issue #210)',
                    'zh-CN': '移除了主页布局切换按钮的奇怪内边距（issue #210）',
                },
                {
                    'en-US':
                        'Fixed: Buttons would be overlapping in the schematic preview edit panel (issue #212)',
                    'zh-CN': '修复了在投影预览编辑面板中按钮重叠的问题。(issue #212)',
                },
                {
                    'en-US':
                        'Fixed overflow of directory in the warning of deleting symlink instances',
                    'zh-CN': '修复了删除符号链接实例的警告中提示的目录溢出的问题',
                },
                {
                    'en-US': 'Fixed the broken live log terminal',
                    'zh-CN': '修复了实时日志无法正常更新的问题',
                },
                {
                    'en-US':
                        'When launcher gets a conflicting cache alias from database, it will now resolve cache conflicts automatically, instead of throwing an error.',
                    'zh-CN':
                        '当启动器从数据库获取到冲突的缓存别名时，现在会自动解决缓存冲突，而不是抛出错误。',
                },
                {
                    'en-US':
                        'Fixed modpack installations failing after remote project metadata was fetched but could not be written to the local cache.',
                    'zh-CN':
                        '修复远程项目元数据已获取成功、但无法写入本地缓存时导致整合包安装失败的问题。',
                },
                {
                    'en-US':
                        'Fixed instances being shown as ready before installation fully completed, which could trigger incorrect refreshes after a failed install.',
                    'zh-CN':
                        '修复实例在安装完全结束前就显示为可用，导致安装失败后仍可能错误刷新的问题。',
                },
                {
                    'en-US':
                        'Fixed canceling a modpack install during override extraction leaving the new instance and partially installed files behind instead of completing rollback.',
                    'zh-CN':
                        '修复在解压整合包覆盖文件时取消安装，回滚未完成并残留新实例及部分安装文件的问题。',
                },
                {
                    'en-US': 'Fixed the issue of the recipe generator crashing in some cases.',
                    'zh-CN': '修复配方生成器中部分情况崩溃的问题。',
                },
                {
                    'en-US':
                        'Fixed the issue of front-end performance blocking when downloading too many small files.',
                    'zh-CN': '修复在下载小文件过多时造成的前端性能阻塞问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.7.3',
        version: '1.7.3',
        publishedAt: '2026-08-10',
        title: {
            'en-US': 'Axolotl Launcher 1.7.3',
            'zh-CN': 'Axolotl Launcher 1.7.3',
        },
        changes: {
            added: [
                {
                    'en-US': 'Added animation for switching launcher pages',
                    'zh-CN': '为启动器页面切换添加了动画',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed cache purging failing when the frontend sends cache types unsupported by the running backend.',
                    'zh-CN': '修复前端发送当前后端不支持的缓存类型时, 清理缓存失败的问题。',
                },
                {
                    'en-US': 'Fixed Curseforge import missing files issues',
                    'zh-CN': '修复 Curseforge 导入缺失文件问题',
                },
                {
                    'en-US':
                        'Fixed the issue when after manually added missing files, the download indicator will wrongly show a downloaded size larger than excepted size.',
                    'zh-CN':
                        '修复手动添加缺失文件后, 下载指示器错误显示已下载文件大小大于预期大小的问题',
                },
                {
                    'en-US':
                        'Fixed the issue when Discord Rich Presence is not reachable, Minecraft can not start properly.',
                    'zh-CN':
                        '修复当 Discord Rich Presence 不可用（超时）时, Minecraft 无法正常启动的问题。',
                },
                {
                    'en-US':
                        'Fixed nsis installer not installing the launcher into the correct specified directory.',
                    'zh-CN': '修复 nsis 安装程序未能将启动器安装到指定目录的问题。',
                },
                {
                    'en-US':
                        'Fixed Minecraft account name fetch blocking splash screen from closing.',
                    'zh-CN':
                        '修复 Minecraft 账号名称获取堵塞导致阻止启动器Splash screen关闭的问题。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'When changing theme color, the shadow color of the launcher now changes accordingly',
                    'zh-CN': '更改主题颜色时, 现在启动器的阴影颜色也会随之变动',
                },
            ],
        },
    },
    {
        id: 'launcher-1.7.2',
        version: '1.7.2',
        publishedAt: '2026-08-10',
        title: {
            'en-US': 'Axolotl Launcher 1.7.2',
            'zh-CN': 'Axolotl Launcher 1.7.2',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added JVM argument presets, currently including Fallen’s Mojang authentication service HTTP forwarding.',
                    'zh-CN': '添加了JVM参数预设功能, 目前内置Fallen的Mojang认证服务HTTP转发。',
                },
                {
                    'en-US':
                        'Added Mojang authentication as a resource mirror configuration to the settings interface, now set to automatic to automatically switch to Fallen’s authentication service when the Mojang authentication service is unavailable. Mitigations include but are not limited to errors such as "Authentication server down" when logging in with a valid account.',
                    'zh-CN':
                        '将Mojang认证作为资源镜像配置添加到设置界面, 现在设置为自动即可在Mojang认证服务不可用时自动切换到Fallen的认证服务。缓解包括但不限于正版登录时出现“认证服务器宕机”之类的报错。',
                },
                {
                    'en-US':
                        'Added a custom UUID configuration for offline login, along with a UUID copy button to directly copy the UUID.',
                    'zh-CN': '离线登陆可以配置自定义UUID, 并且添加了UUID复制按钮, 可直接复制UUID。',
                },
                {
                    'en-US':
                        'Added a collapse button for ungrouped instances, allowing users to collapse and hide the list of ungrouped instances.',
                    'zh-CN': '为未分组的实例添加了折叠按钮, 可以折叠隐藏未分组的实例列表。',
                },
                {
                    'en-US':
                        'Added automatic backup of instance settings to the instance folder, allowing users to restore the instance after a database loss.',
                    'zh-CN': '数据库将自动备份实例的设置到实例文件夹, 以便在数据库丢失后恢复实例。',
                },
                {
                    'en-US':
                        'Added automatic backup of instance settings to the instance folder, allowing users to restore the instance after a database loss.',
                    'zh-CN': '支持导入本就是本启动器的实例文件夹, 会完全保留实例设置。',
                },
                {
                    'en-US':
                        'Added a "Auto Import Missing Files" button in Settings. You can also customize the monitoring location. When enabled, the launcher will automatically scan files in the monitoring location and automatically import missing files into the instance when scenarios such as downloading an integration package fail.',
                    'zh-CN':
                        '在设置中新增了自动导入缺失文件开关按钮, 并可自定义监控位置。当启用时, 启动器会自动扫描监控位置的文件, 并将下载整合包等场景文件下载失败时, 自动把缺失的文件导入到实例中。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed the issue of Chinese encoding parsing errors in the Location header returned by mirror sites.',
                    'zh-CN': '修复了镜像站返回Location 头中中文编码方式解析错误的问题。',
                },
                {
                    'en-US':
                        'Fixed the issue of database records for renamed files being lost during migration, now automatically merging and migrating records based on hash, and rebuilding ownership based on Modrinth hash when original ownership is lost.',
                    'zh-CN':
                        '现在会自动按照hash合并、迁移重命名文件的数据库记录, 在原归属丢失时依据 Modrinth hash 重建归属。',
                },
                {
                    'en-US':
                        'Fixed update checks for mods and other instance content using a permanent cache, so newly published updates could stay hidden even after refreshing; refreshing now rechecks the latest versions.',
                    'zh-CN':
                        '修复实例中模组等内容的更新检查使用永久缓存, 发布新版本后刷新仍不显示的问题；现在刷新会重新检查最新版本。',
                },
                {
                    'en-US':
                        'Fixed false "update available" badges when the installed file was already included in the target version or the installed version was identified incorrectly.',
                    'zh-CN':
                        '修复已安装文件已包含在目标版本中、或当前安装版本被识别错误时, 没有新版本却仍显示“可更新”的问题。',
                },
            ],
            changed: [
                {
                    'en-US': 'Removed the shadow around the recipe generator background edge',
                    'zh-CN': '移除了配方生成器背景边缘的阴影',
                },
                {
                    'en-US':
                        'When downloading modpacks and other files, if a mod download fails, the launcher now provides three options to continue downloading the modpack: "Launcher re-download", "Manual import of missing files", and "Monitor folder for automatic import of files". This avoids rolling back the entire download due to a single file failure.',
                    'zh-CN':
                        '当下载整合包等文件时, 如果模组下载失败, 现在会提供 启动器重新下载/手动导入缺失文件/监控文件夹自动导入文件 三个选项来继续下载整合包, 避免一个文件下载失败直接全部回滚。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.7.1',
        version: '1.7.1',
        publishedAt: '2026-08-08',
        title: {
            'en-US': 'Axolotl Launcher 1.7.1',
            'zh-CN': 'Axolotl Launcher 1.7.1',
        },
        changes: {
            added: [
                {
                    'en-US': 'Added zh-cn locales for seed map biome picker',
                    'zh-CN': '为种子地图中的群系选择器添加了中文本地化',
                },
                {
                    'en-US': 'Added progress display for exporting modpacks.',
                    'zh-CN': '为导出整合包添加了进度显示。',
                },
                {
                    'en-US':
                        'Added a recipe generator in Lab for creating custom crafting tables and other datapacks.',
                    'zh-CN': '实验室新增配方生成器, 可自制合成表等数据包。',
                },
                {
                    'en-US': 'Added a mod translation tool in Lab for translating mod content.',
                    'zh-CN': '实验室新增模组翻译工具, 可翻译模组内容。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed the installer Browse buttons not opening a folder picker when the default destination did not exist yet.',
                    'zh-CN':
                        '修复默认目标目录尚未创建时, 安装程序的“浏览”按钮无法打开文件夹选择器的问题。',
                },
                {
                    'en-US':
                        'Fixed the installer remaining open after installation when Launch when complete was selected; it now closes after the launcher starts successfully and stays open if launching fails.',
                    'zh-CN':
                        '修复勾选“完成后启动”时安装程序不会自动退出的问题；启动器成功启动后安装程序会退出, 启动失败时则保留窗口。',
                },
                {
                    'en-US':
                        'Fixed the issue of the maximum page number being displayed incorrectly on the search page.',
                    'zh-CN': '修复搜索页面最大页码显示错误的问题',
                },
                {
                    'en-US': 'Fixed some issues on Linux.',
                    'zh-CN': '修复了 Linux 下的一些问题。',
                },
            ],
            changed: [
                {
                    'en-US': 'Improved performance when exporting modpacks.',
                    'zh-CN': '优化了导出整合包时的性能问题',
                },
                {
                    'en-US':
                        'Fixed the issue of search result translations being switched from the general translation API to mcim.',
                    'zh-CN': '将搜索结果的翻译由通用翻译API切换至mcim',
                },
            ],
        },
    },
    {
        id: 'launcher-1.7.0',
        version: '1.7.0',
        publishedAt: '2026-08-06',
        title: {
            'en-US': 'Axolotl Launcher 1.7.0',
            'zh-CN': 'Axolotl Launcher 1.7.0',
        },
        changes: {
            added: [
                {
                    'en-US': 'Added AI integrations for translation and launcher assistance.',
                    'zh-CN': '新增 AI 集成功能, 支持翻译和启动器辅助功能。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Improved translation logic and AI integration for more consistent results.',
                    'zh-CN': '优化翻译逻辑和 AI 集成, 提升翻译结果的一致性。',
                },
                {
                    'en-US':
                        'Simplified download error dialogs to make failures easier to understand and recover from.',
                    'zh-CN': '简化下载错误提示框, 让失败原因和恢复操作更清晰。',
                },
                {
                    'en-US':
                        'Improved mod-related downloads for more reliable content installation.',
                    'zh-CN': '优化模组相关下载, 提升内容安装的可靠性。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed downloads failing when the connection was slow but still active.',
                    'zh-CN': '修复网络速度较低但仍在传输时下载失败的问题。',
                },
                {
                    'en-US':
                        'Fixed Minecraft account avatars sometimes remaining on the default skin after startup; failed skin loads now retry automatically and refresh after navigation.',
                    'zh-CN':
                        '修复 Minecraft 账号头像在启动后偶尔持续显示默认皮肤的问题；皮肤加载失败后现在会自动重试, 并在切换页面时重新获取。',
                },
                {
                    'en-US':
                        'Fixed an issue where the import instance window would flash all import options when closed or when clicking the "What can I drop?" button.',
                    'zh-CN':
                        '修复了导入实例窗口关闭或点击 我可以拖入什么 按钮时, 全部导入选项闪现的问题',
                },
            ],
        },
    },
    {
        id: 'launcher-1.6.12',
        version: '1.6.12',
        publishedAt: '2026-08-04',
        title: {
            'en-US': 'Axolotl Launcher 1.6.12',
            'zh-CN': 'Axolotl Launcher 1.6.12',
        },
        changes: {
            added: [
                {
                    'en-US': 'Completely redesigned homepage with widgetized components',
                    'zh-CN': '完全重新设计主页, 使其小组件化',
                },
            ],
            changed: [
                {
                    'en-US': 'Enhanced Windows icon rendering',
                    'zh-CN': '优化软件在Windows下图标表现',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'CurseForge files bundled inside a modpack now remain in the modpack group, and existing instances are reconciled automatically without reclassifying user-added content.',
                    'zh-CN':
                        'CurseForge 整合包内置的文件现在会正确归入整合包分组；已有实例会自动校准, 且不会误归类用户后来添加的内容。',
                },
                {
                    'en-US':
                        'Modpack group rows now fall back to the instance icon when provider artwork is missing.',
                    'zh-CN': '整合包平台图标缺失时, 内容分组现在会正确回落显示实例图标。',
                },
                {
                    'en-US':
                        'Fixed local mods without a content record failing to enable or disable.',
                    'zh-CN': '修复未建立内容记录的本地 Mod 无法正常启用或禁用的问题。',
                },
                {
                    'en-US':
                        'Fixed content toggles reverting visually after a mod was successfully enabled or disabled.',
                    'zh-CN': '修复 Mod 成功启用或禁用后, 内容开关在界面上回弹的问题。',
                },
                {
                    'en-US':
                        'Fixed slow but active downloads being repeatedly canceled when they fell below the route-switching speed threshold; fallback attempts now continue until completion.',
                    'zh-CN':
                        '修复弱网下仍在传输的下载因低于线路切换速度阈值而被反复中止的问题；保底下载现在会持续到完成。',
                },
                {
                    'en-US':
                        'Fixed modpack missing-file warnings so affected files are named and can be restored directly; blank CurseForge mirror responses and stale states no longer leave files stuck as missing.',
                    'zh-CN':
                        '修复整合包文件缺失提示：现在会列出具体文件并可直接恢复；CurseForge 镜像空响应和陈旧状态不再导致文件持续显示为缺失。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.6.11',
        version: '1.6.11',
        publishedAt: '2026-08-04',
        title: {
            'en-US': 'Axolotl Launcher 1.6.11',
            'zh-CN': 'Axolotl Launcher 1.6.11',
        },
        changes: {
            added: [
                {
                    'en-US':
                        "The world editor can change a world's game mode, difficulty, cheats toggle and seed.",
                    'zh-CN': '世界编辑器支持修改存档的游戏模式、难度、作弊开关与世界种子。',
                },
                {
                    'en-US':
                        'Game rules can now be edited with localized names, category grouping, search, and one-click reset to the vanilla default.',
                    'zh-CN':
                        '支持编辑游戏规则：规则名称已本地化, 按分类分组, 可搜索并一键恢复默认值。',
                },
                {
                    'en-US':
                        'The world editor backs up level.dat before saving and stays read-only while the world is open in game.',
                    'zh-CN':
                        '世界编辑器保存前会自动备份 level.dat, 存档正在游戏中打开时会自动进入只读状态。',
                },
                {
                    'en-US':
                        'Added automatic high-performance GPU selection for Minecraft on Linux, supporting AMD and NVIDIA systems.',
                    'zh-CN':
                        '新增 Linux 高性能显卡自动选择, 支持 AMD 和 NVIDIA 显卡运行 Minecraft。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Editing a singleplayer world now opens a full editor page instead of a small dialog.',
                    'zh-CN': '单人存档的“编辑”入口从小弹窗升级为完整的编辑页面。',
                },
                {
                    'en-US':
                        'Improved the Traditional Chinese (Taiwan) interface translation with hundreds of revised entries. Thanks to @DonkeyBear for the contribution.',
                    'zh-CN':
                        '改进繁体中文（台湾）界面翻译：修订数百条文案。感谢 @DonkeyBear 的贡献。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed an upgrade failure that could prevent the launcher from opening when existing modpack content contained duplicate records.',
                    'zh-CN': '修复旧版整合包内容存在重复记录时升级失败, 导致启动器无法启动的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.6.10',
        version: '1.6.10',
        publishedAt: '2026-08-03',
        title: {
            'en-US': 'Axolotl Launcher 1.6.10',
            'zh-CN': 'Axolotl Launcher 1.6.10',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Minecraft account avatars now render supported skin outer layers with a layered 2D effect and silhouette shadow.',
                    'zh-CN':
                        'Minecraft 账号头像现支持渲染皮肤外层, 并以分层 2D 效果和轮廓阴影显示。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Reworked instance content management so local files and modpack groups remain visible and manageable when an online provider is unavailable.',
                    'zh-CN':
                        '重构实例内容管理, 在线内容提供方不可用时, 本地文件和整合包分组仍会完整显示并可正常管理。',
                },
                {
                    'en-US':
                        'One-click content updates now update only content added after installation; modpack updates remain separate and preserve added content and local overrides.',
                    'zh-CN':
                        '一键更新现在仅更新安装整合包后添加的内容；整合包更新保持独立, 并会保留后装内容和本地覆盖。',
                },
                {
                    'en-US':
                        'Launcher networking now follows the operating system proxy automatically without a separate proxy toggle.',
                    'zh-CN': '启动器网络现在会自动跟随操作系统代理, 无需单独配置代理开关。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed Minecraft account avatars sometimes failing to display or shifting when hovering account options.',
                    'zh-CN':
                        '修复 Minecraft 账号头像偶尔无法显示, 以及悬停账号选项时发生抖动的问题。',
                },
                {
                    'en-US': 'Fixed an oversized border around the expanded account selector.',
                    'zh-CN': '修复账号选择框展开时出现粗重边框的问题。',
                },
                {
                    'en-US':
                        'Fixed CurseForge author-restricted files opening invalid download pages, failing to import after browser download, or reporting completion before all files were present.',
                    'zh-CN':
                        '修复 CurseForge 作者限制文件打开错误下载页、浏览器下载后无法导入, 以及文件未齐时提前提示完成的问题。',
                },
                {
                    'en-US':
                        'Fixed incorrect content counts and missing-file warnings caused by shader configuration sidecar files being treated as shader packs.',
                    'zh-CN':
                        '修复光影配置附属文件被误识别为光影包, 导致内容数量和文件缺失提示错误的问题。',
                },
                {
                    'en-US':
                        'Fixed content refresh and manual import operations intermittently failing because the local database was locked.',
                    'zh-CN': '修复内容刷新和手动导入偶发因本地数据库锁定而失败的问题。',
                },
                {
                    'en-US':
                        'Fixed incomplete faces on blocks next to observers, redstone dust, lanterns, hoppers, repeaters, extended pistons, and other non-full blocks in Schematic workshop.',
                    'zh-CN':
                        '修复了投影工坊中侦测器、红石粉、灯笼、漏斗、中继器、伸出的活塞及其他非完整方块导致相邻方块渲染不全的问题。',
                },
                {
                    'en-US':
                        'Fixed the camera occasionally changing direction abruptly during smooth mouse movement in read-only walk preview.',
                    'zh-CN': '修复了只读漫游预览中平滑移动鼠标时视角方向偶尔突变的问题。',
                },
                {
                    'en-US':
                        'Fixed walk speed adjustment by scroll wheel conflicting with scrolling the materials list.',
                    'zh-CN': '修复了只读漫游预览中滚轮调速与材料列表滚动冲突的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.6.9',
        version: '1.6.9',
        publishedAt: '2026-08-02',
        title: {
            'en-US': 'Axolotl Launcher 1.6.9',
            'zh-CN': 'Axolotl Launcher 1.6.9',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Launcher will now show a discord rich presence binded to Axolotl Launcher.',
                    'zh-CN': '启动器现在会显示 Axolotl Launcher 的 Discord Rich Presence。',
                },
                {
                    'en-US':
                        'Launcher will now show a discord rich presence with a more detailed status.',
                    'zh-CN': '启动器现在会显示带有更详细状态的 Discord Rich Presence。',
                },
                {
                    'en-US':
                        'Added download source priority controls and an optional system proxy setting.',
                    'zh-CN': '新增下载源优先级选项与可选的系统代理设置。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Improved download routing, concurrency, segmented transfers, and stalled-tail recovery for faster installs.',
                    'zh-CN': '优化下载路由、并发、分段传输与慢尾恢复, 提升整体安装速度。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed inaccurate speed and ETA reporting and downloads appearing stuck at 99% or 100%.',
                    'zh-CN': '修复下载速度与剩余时间显示不准, 以及进度卡在 99% 或 100% 的问题。',
                },
                {
                    'en-US':
                        'Fixed the issue of administrator judgment on Windows not matching actual needs.',
                    'zh-CN': '修复了Windows下管理员判断与实际需求不符的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.6.8',
        version: '1.6.8',
        publishedAt: '2026-08-02',
        title: {
            'en-US': 'Axolotl Launcher 1.6.8',
            'zh-CN': 'Axolotl Launcher 1.6.8',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Mods and resource packs that are not linked to an online project now show the icon packed inside the file.',
                    'zh-CN': '未关联到线上项目的模组与资源包,现在会显示包内自带的图标。',
                },
                {
                    'en-US':
                        'Added a rollback button for content updates, allowing users to revert to the previous version after updating mods, resource packs, and other content.',
                    'zh-CN':
                        '新增内容更新后悔药,现在更新Mod、资源包等内容后,提供一个按钮可以回退到上一个版本。',
                },
                {
                    'en-US':
                        'Fixed schematics stored in nested folders not being recognized, now they are folded into a hierarchical view.',
                    'zh-CN': '实例内容页面的投影项右边添加了编辑按钮,可直接导入投影工坊。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Text in the launcher interface can no longer be selected by mouse by accident; editable fields are still selectable.',
                    'zh-CN': '界面文本不再能被鼠标直接选中,避免误选；输入框等可编辑区域不受影响。',
                },
                {
                    'en-US':
                        'Optimized the caching of empty responses from online sources, which previously would be cached for 30 minutes and caused a poor experience; now empty responses are treated as unavailable, automatically falling back to available sources and updating immediately on next launch.',
                    'zh-CN':
                        '优化空返回也会被写入缓存,必须等待30min的不好体验,现在遇到空返回时判断为不可用,自动回退到可用源且下次启动立即更新。',
                },
                {
                    'en-US':
                        'Refactored and cleaned up legacy code paths for better reliability and easier maintenance.',
                    'zh-CN': '重构并清理了部分历史遗留代码,提升稳定性与可维护性。',
                },
                {
                    'en-US':
                        'Improved nested-folder detection for modpacks and other resources, so files in deeper directories are recognized correctly.',
                    'zh-CN':
                        '增强了整合包等资源的嵌套识别,深层目录甚至是压缩包中的文件现在能被正确识别。',
                },
                {
                    'en-US': 'Improved performance when enabling or disabling resources in bulk.',
                    'zh-CN': '提升了批量修改资源启用状态时的性能。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed the issue of the toggle switch bouncing back when disabling content, now the switch follows correctly.',
                    'zh-CN': '修复了禁用内容时开关回弹的现象,现在开关正常跟手。',
                },
                {
                    'en-US':
                        'The custom system prompt for OpenAI-compatible translation services is now saved correctly and used for translations.',
                    'zh-CN':
                        '修复了 OpenAI 兼容翻译服务的自定义系统提示词无法保存的问题,现在会正确保存并在翻译时生效。',
                },
                {
                    'en-US':
                        'Fixed legacy Modrinth code so the right-click icon edit button now leads to the correct instance edit page instead of a blank page.',
                    'zh-CN':
                        '修复曾经modrinth遗留代码, 右键图标的编辑按钮现在通向正确的实例编辑界面而非空白页。',
                },
                {
                    'en-US':
                        'Fixed the conflict between global drag-and-drop import and the Schematic workshop; dragging and dropping schematic files in the Schematic workshop now imports them directly into the workshop instead of globally.',
                    'zh-CN':
                        '修复全局拖拽导入和投影工坊的打架问题,在投影工坊界面拖拽导入的投影文件现在会直接导入到投影工坊而不是全局导入。',
                },
                {
                    'en-US':
                        'Fixed the issue of download tasks not being cancellable, now they can be cancelled normally.',
                    'zh-CN': '修复了下载任务无法取消的问题,现在可以正常取消下载任务。',
                },
                {
                    'en-US': 'Fixed the issue of some files being locked in certain cases.',
                    'zh-CN': '修复了部分情况下的文件自锁问题。',
                },
                {
                    'en-US': 'Forge and NeoForge mods now show their name and icon correctly.',
                    'zh-CN': '修复了 Forge/NeoForge 模组无法正常显示名称与图标的问题。',
                },
                {
                    'en-US':
                        'Fixed CurseForge projects with more than 50 files showing an incomplete version list; all published versions now appear.',
                    'zh-CN':
                        '修复了 CurseForge 项目文件数超过 50 时版本列表不翻页的问题,现在会显示全部已发布版本。',
                },
                {
                    'en-US': 'Fixed a crash that could occur when uploading files.',
                    'zh-CN': '修复了上传文件时可能崩溃的问题。',
                },
                {
                    'en-US':
                        'Fixed schematics stored in nested folders not being recognized, now they are folded into a hierarchical view.',
                    'zh-CN':
                        '修复了嵌套在子文件夹中的投影文件无法被识别的问题,现在会折叠分级显示文件层级。',
                },
                {
                    'en-US': 'Fixed an issue where mods could not be disabled properly.',
                    'zh-CN': '修复了模组无法被正常关闭的问题。',
                },
                {
                    'en-US':
                        'Fixed an OOM issue caused by a low-performance upload interface, which has now been removed.',
                    'zh-CN': '修复了低性能的上传接口导致的OOM问题,现在直接移除了这个接口。',
                },
                {
                    'en-US':
                        'Fixed an issue where resources were not displayed correctly after adding them without an immediate refresh; a refresh button is now provided to manually refresh the resource list.',
                    'zh-CN':
                        '修复了添加资源后没有立即刷新导致的资源显示不正确的问题,现在提供一个刷新按钮来手动刷新资源列表。',
                },
                {
                    'en-US': 'Resolved several known issues.',
                    'zh-CN': '解决了一些已知问题。',
                },
            ],
            security: [
                {
                    'en-US': 'Added extra safeguards for unusual edge cases.',
                    'zh-CN': '针对部分极端情况增加了安全处理,提升健壮性。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.6.7',
        version: '1.6.7',
        publishedAt: '2026-08-01',
        title: {
            'en-US': 'Axolotl Launcher 1.6.7',
            'zh-CN': 'Axolotl Launcher 1.6.7',
        },
        changes: {
            fixed: [
                {
                    'en-US':
                        'Fixed schematics saved with reversed selection axes appearing upside down or mirrored in Schematic workshop.',
                    'zh-CN': '修复了使用反向选区轴保存的投影在投影工坊中上下颠倒或镜像的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.6.6',
        version: '1.6.6',
        publishedAt: '2026-08-01',
        title: {
            'en-US': 'Axolotl Launcher 1.6.6',
            'zh-CN': 'Axolotl Launcher 1.6.6',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Imported instances now automatically recognize and set icons based on their mod loader.',
                    'zh-CN': '导入的实例现在会根据加载器自动识别并设置图标。',
                },
                {
                    'en-US':
                        'Added Schematic workshop in Lab. Open local or instance .litematic and .schem files to inspect builds in 3D, measure and manage layers and materials, edit blocks, and export your work.',
                    'zh-CN':
                        '实验室新增投影工坊：可打开本地或实例内的 .litematic 和 .schem 文件, 在 3D 工作区查看建筑、测量并管理层级和材料、编辑方块, 以及导出修改后的投影。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Adjusted the position of source filter buttons on the Discover page for better usability.',
                    'zh-CN': '调整了发现页的来源筛选按钮位置, 提升使用体验。',
                },
                {
                    'en-US':
                        'Manual CurseForge downloads skipped during an installation now remain listed after the task finishes, making them easier to complete later.',
                    'zh-CN':
                        '安装过程中跳过的 CurseForge 手动下载现在会在任务完成后保留在列表中, 便于稍后完成。',
                },
            ],
            fixed: [
                {
                    'en-US': 'Fixed breadcrumbs not matching the actual page navigation.',
                    'zh-CN': '修复了面包屑与实际页面不一致的问题。',
                },
                {
                    'en-US':
                        'Fixed Modrinth update checks so CurseForge-tracked files are not suggested as Modrinth updates, while eligible manually added content can still be matched.',
                    'zh-CN':
                        '修复 Modrinth 更新检查：由 CurseForge 跟踪的文件不再被当作 Modrinth 更新推荐, 同时符合条件的手动添加内容仍可匹配更新。',
                },
                {
                    'en-US':
                        'Fixed the issue of external import of modpacks not being able to update mods with one click',
                    'zh-CN': '修复了外部导入整合包无法一键更新mod的问题。',
                },
                {
                    'en-US': 'Fixed the issue of CF limiting resource downloads in some cases',
                    'zh-CN': '修复了部分情况下CF限制资源下载提示消失问题。',
                },
                {
                    'en-US': 'Fixed some Chinese copywriting issues.',
                    'zh-CN': '修复了部分中文文案。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.6.5',
        version: '1.6.5',
        publishedAt: '2026-07-31',
        title: {
            'en-US': 'Axolotl Launcher 1.6.5',
            'zh-CN': 'Axolotl Launcher 1.6.5',
        },
        changes: {
            fixed: [
                {
                    'en-US': 'Fixed the issue of disappearing online content',
                    'zh-CN': '修复了联机消失问题',
                },
                {
                    'en-US': 'Fixed the issue of some code being rolled back',
                    'zh-CN': '修复了部分代码被回滚的情况',
                },
                {
                    'en-US': 'Fixed some known issues',
                    'zh-CN': '解决了一些已知问题',
                },
            ],
        },
    },
    {
        id: 'launcher-1.6.4',
        version: '1.6.4',
        publishedAt: '2026-07-31',
        title: {
            'en-US': 'Axolotl Launcher 1.6.4',
            'zh-CN': 'Axolotl Launcher 1.6.4',
        },
        changes: {
            changed: [
                {
                    'en-US': 'Improved download speed for more efficient content installation.',
                    'zh-CN': '优化下载速度, 内容安装更加高效。',
                },
                {
                    'en-US':
                        'Disabled automatic updates in portable mode. Portable users should update manually from GitHub.',
                    'zh-CN': '便携模式下禁用自动更新, 便携版用户请前往 GitHub 手动更新。',
                },
                {
                    'en-US':
                        'Removed automatic redirect to the Create page when no instances exist. Users can now view the empty home page.',
                    'zh-CN': '移除了无实例时自动跳转到创建页面的行为, 现在可以正常浏览空白首页。',
                },
                {
                    'en-US':
                        'Optimized instance page caching to avoid reloading data on every visit.',
                    'zh-CN': '优化实例页面缓存机制, 避免每次访问时重新加载数据。',
                },
                {
                    'en-US':
                        'Enhanced the instance content page refresh button to re-fetch mod online information.',
                    'zh-CN': '实例内容页面的刷新按钮现在可以重新获取模组的在线信息。',
                },
            ],
            added: [
                {
                    'en-US':
                        'Added a back-to-top button on the instance content page for easier navigation.',
                    'zh-CN': '实例内容页面新增回到顶部按钮, 长页面浏览更加便捷。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.6.1',
        version: '1.6.1',
        publishedAt: '2026-07-29',
        title: {
            'en-US': 'Axolotl Launcher 1.6.1',
            'zh-CN': 'Axolotl Launcher 1.6.1',
        },
        changes: {
            changed: [
                {
                    'en-US':
                        'Redesigned Java management with clearer default-version controls and a more streamlined download experience.',
                    'zh-CN':
                        '优化 Java 管理界面与交互, 更清晰地管理各版本默认 Java, 并简化下载流程。',
                },
                {
                    'en-US':
                        'Improved the Downloads page layout and actions for easier task management.',
                    'zh-CN': '优化下载页面的布局与操作, 下载任务管理更加便捷。',
                },
            ],
            fixed: [
                {
                    'en-US': 'Fixed the game version selector being obscured on the Seed Map page.',
                    'zh-CN': '修复种子地图中的游戏版本选择器被意外遮挡的问题。',
                },
                {
                    'en-US':
                        'Fixed Minecraft being incorrectly reported as crashed after a normal exit.',
                    'zh-CN': '修复正常退出游戏后被错误报告为崩溃的问题。',
                },
                {
                    'en-US': 'Fixed missing dependencies in macOS builds.',
                    'zh-CN': '修复 macOS 构建缺少依赖的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.6.0',
        version: '1.6.0',
        publishedAt: '2026-07-28',
        title: {
            'en-US': 'Axolotl Launcher 1.6.0',
            'zh-CN': 'Axolotl Launcher 1.6.0',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added Lab with a gradient color generator and a Java Edition Seed Map.',
                    'zh-CN': '新增实验室, 首批提供渐变颜色生成器和 Java 版种子地图。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Improved download routing, retries, and progress reporting for more reliable installs.',
                    'zh-CN': '优化下载源切换、重试与进度展示, 提升安装下载的稳定性。',
                },
                {
                    'en-US': 'Changed the way the launcher handles modpack parsing.',
                    'zh-CN': '重写了加载器版本和类型的解析方式。',
                },
                {
                    'en-US':
                        'Changed some frontend code left by vibe and replaced it with native components.',
                    'zh-CN': '重写了一些vibe留下的其它代码。',
                },
                {
                    'en-US':
                        'To avoid confusion caused by loaders that have not yet been parsed during batch imports, instances are now imported one by one with progress displayed.',
                    'zh-CN':
                        '为避免批量导入过程中还未来得及解析的加载器造成误解, 现在逐个导入实例并显示进度',
                },
                {
                    'en-US':
                        'Improved the Linux desktop file (.desktop) with Comment, Keywords, StartupWMClass, and StartupNotify fields; added x-scheme-handler/axolotl protocol association and Chinese localization; and set WEBKIT_DISABLE_DMABUF_RENDERER=1 for Exec.',
                    'zh-CN':
                        '优化 Linux 桌面文件（.desktop）：补充 Comment、Keywords、StartupWMClass、StartupNotify 等字段, 添加 x-scheme-handler/axolotl 协议关联与中文本地化, 并为 Exec 添加 WEBKIT_DISABLE_DMABUF_RENDERER=1 环境变量。',
                },
                {
                    'en-US':
                        'Replaced Tauri template variables in the Linux desktop file template with fixed values, ensuring the built .desktop file uses "Axolotl Launcher" directly for its name, icon, and executable.',
                    'zh-CN':
                        '将 Linux 桌面文件模板从 Tauri 模板变量格式改为固定值格式, 确保编译后的 .desktop 文件直接使用 "Axolotl Launcher" 作为名称、图标和可执行文件。',
                },
            ],
            fixed: [
                {
                    'en-US': 'Fixed the skin page failing to import skins.',
                    'zh-CN': '修复了皮肤页面无法导入皮肤的问题。',
                },
                {
                    'en-US': 'Fixed the import page failing to import instances.',
                    'zh-CN': '修复了导入界面无法正常导入的bug。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.5.5',
        version: '1.5.5',
        publishedAt: '2026-07-26',
        title: {
            'en-US': 'Axolotl Launcher 1.5.5',
            'zh-CN': 'Axolotl Launcher 1.5.5',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'The offline mode notice now has a refresh button to re-check the session server connection without restarting the launcher.',
                    'zh-CN':
                        '离线模式提示中新增刷新按钮, 无需重启启动器即可重新检测会话服务器连接状态。',
                },
                {
                    'en-US':
                        'Interrupted downloads of large files now resume from where they left off instead of restarting from zero, including after switching download sources or retrying a failed install.',
                    'zh-CN':
                        '大文件下载中断后现在会从断点继续, 而不是从头重新下载——切换下载源或重试失败的安装时同样生效。',
                },
                {
                    'en-US':
                        'Project pages now link to the matching MC Mod (mcmod.cn) wiki page — in the sidebar links and the top-right menu — when the project is found in the bundled wiki index. Works for both Modrinth and CurseForge projects.',
                    'zh-CN':
                        '项目详情页现在会链接到对应的 MC 百科（mcmod.cn）页面——位于侧栏相关链接和右上角菜单中, 仅当项目能在内置百科索引中找到时显示。Modrinth 和 CurseForge 项目均支持。',
                },
            ],
            changed: [
                {
                    'en-US':
                        "Checking a modpack's contents no longer loads the entire pack file into memory; it now streams to the download cache and is reused by a later install of the same version.",
                    'zh-CN':
                        '解析整合包内容时不再将整个整合包文件载入内存, 而是流式下载到缓存, 之后安装同一版本时可直接复用。',
                },
                {
                    'en-US':
                        'Leftover partial download files that have not been touched for a week are now cleaned up automatically on launch.',
                    'zh-CN': '启动时会自动清理超过一周未使用的下载临时文件。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed a freeze caused by an infinite loop when closing the import method dialog, and its Cancel action is now a real button.',
                    'zh-CN':
                        '修复了关闭导入方式弹窗时因无限循环导致卡死的问题, 同时「取消」现在是真正的按钮。',
                },
                {
                    'en-US':
                        'Forge, Fabric, and NeoForge files can now fall back to their official servers when download mirrors are unavailable or have not synced a newly released version yet.',
                    'zh-CN':
                        '当下载镜像不可用或尚未同步新发布的版本时, Forge、Fabric 和 NeoForge 文件现在会回退到官方服务器下载。',
                },
                {
                    'en-US':
                        'Servers that mishandle multi-connection downloads are now remembered during a session, so large files stop wasting a doomed segmented attempt before every download.',
                    'zh-CN':
                        '不支持多线程分段下载的服务器现在会在会话内被记住, 大文件不再每次下载都先经历一轮注定失败的分段尝试。',
                },
                {
                    'en-US':
                        'Two downloads writing the same file at the same time can no longer corrupt each other’s temporary data.',
                    'zh-CN': '同时写入同一文件的两个下载任务不再会相互破坏临时数据。',
                },
                {
                    'en-US':
                        'Importing an instance no longer shows a success notification before the import actually finishes — failures now report an error instead of a false success.',
                    'zh-CN':
                        '导入实例不再在导入真正完成前提示成功——导入失败时现在会提示错误, 而不是错误地提示成功。',
                },
                {
                    'en-US':
                        'Changing the app directory now moves shared instance links without moving or copying their original files.',
                    'zh-CN': '更改应用目录时, 现在仅迁移共享实例链接, 不再移动或复制其原始文件。',
                },
                {
                    'en-US':
                        'Creating a custom instance once again defaults its icon to the selected mod loader (Fabric, Forge, Quilt, NeoForge) instead of the generic placeholder.',
                    'zh-CN':
                        '创建自定义实例时, 图标重新默认使用所选加载器的图标（Fabric、Forge、Quilt、NeoForge）, 不再是通用占位图。',
                },
                {
                    'en-US':
                        'Loader and other newer built-in instance icons now display without the avatar frame, matching the rest of the built-in icons.',
                    'zh-CN':
                        '加载器及其他较新的内置实例图标现在与其余内置图标一致, 不再带边框显示。',
                },
                {
                    'en-US':
                        'Fixed the launcher failing to start with a "Cannot save an incomplete Java installation" error when a leftover unfinished Java download was found while changing the app directory or migrating old launcher data.',
                    'zh-CN':
                        '修复更改应用目录或迁移旧启动器数据时, 遗留的未完成 Java 下载会导致启动器无法启动并报 "Cannot save an incomplete Java installation" 错误的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.5.4',
        version: '1.5.4',
        publishedAt: '2026-07-25',
        title: {
            'en-US': 'Axolotl Launcher 1.5.4',
            'zh-CN': 'Axolotl Launcher 1.5.4',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added a transparent background option in Settings > Appearance, with a slider to control how much of your desktop shows through the launcher window.',
                    'zh-CN':
                        '设置 > 外观新增「透明背景」选项, 可通过滑块调节桌面透过启动器窗口显示的程度。',
                },
                {
                    'en-US':
                        'Added a background blur toggle for the transparent background, frosting whatever shows through the window.',
                    'zh-CN': '透明背景新增「背景模糊」开关, 可将透出的画面做磨砂玻璃处理。',
                },
                {
                    'en-US': 'Added powerful modpack parsing functionality.',
                    'zh-CN': '整合包强力解析功能',
                },
                {
                    'en-US': 'Automatically set instance icons to match their mod loader.',
                    'zh-CN': '自动设置实例图标为加载器图标。',
                },
            ],
            fixed: [
                {
                    'en-US': 'Fixed frontend display errors during modpack import.',
                    'zh-CN': '修复整合包导入时的前端显示错误',
                },
            ],
        },
    },
    {
        id: 'launcher-1.5.3',
        version: '1.5.3',
        publishedAt: '2026-07-25',
        title: {
            'en-US': 'Axolotl Launcher 1.5.3',
            'zh-CN': 'Axolotl Launcher 1.5.3',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added translation for new entries, allowing the translation feature to be applied to titles and descriptions outside of entries.',
                    'zh-CN': '新增条目翻译功能, 让翻译功能可以应用到条目外的标题和介绍。',
                },
            ],
            fixed: [
                {
                    'en-US': 'Urgent fix for critical bugs in the previous version',
                    'zh-CN': '紧急修复上个版本严重bug',
                },
                {
                    'en-US':
                        'Transient Windows file locks are now retried during downloads, and persistent lock errors identify the process holding the file when Windows can report it.',
                    'zh-CN':
                        '下载时遇到短暂的 Windows 文件占用将自动重试；若持续失败,Windows 能识别时会在错误中显示占用文件的进程。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Changed the way the module loader is recognized when importing instances, using a more aggressive strategy',
                    'zh-CN': '更改导入实例时模组加载器的识别方式,采用更激进的策略。',
                },
                {
                    'en-US':
                        'Changed the way the import type is detected, using a more conservative strategy',
                    'zh-CN': '更改导入类型探测的方式,采用更保守的策略。',
                },
                {
                    'en-US':
                        'Changed some frontend code left by vibe and replaced it with native components',
                    'zh-CN': '修改了一些曾经vibe留下的前端代码,换为原生组件。',
                },
                {
                    'en-US':
                        'Changed the scanning logic to optimize some parts of the import scanning, improving compatibility.',
                    'zh-CN': '修改扫描逻辑, 优化导入扫描的部分石山, 提升兼容性。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.5.2',
        version: '1.5.2',
        publishedAt: '2026-07-25',
        title: {
            'en-US': 'Axolotl Launcher 1.5.2',
            'zh-CN': 'Axolotl Launcher 1.5.2',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Drag and drop mods, resource packs, shader packs, world saves, schematic files, and launcher instances anywhere in the launcher for instant import — no need to navigate menus.',
                    'zh-CN':
                        '新增全局拖拽功能：直接拖入模组、资源包、光影包、存档、投影文件及启动器, 即可快速导入, 无需在菜单中翻找。',
                },
                {
                    'en-US':
                        'Added schematic file management — import and manage .schematic and .litematica files alongside your mods and worlds.',
                    'zh-CN':
                        '新增原理图管理：支持导入和管理 .schematic 及 .litematica 格式的结构投影文件。',
                },
                {
                    'en-US':
                        'Added mod import validation — when installing a mod, the launcher now checks if it is compatible with your current Minecraft version and mod loader, and warns you before installing if something does not match.',
                    'zh-CN':
                        '新增模组导入校验：安装模组时, 启动器会自动检测其与当前 Minecraft 版本和加载器的兼容性, 不匹配时会提前提醒。',
                },
                {
                    'en-US':
                        'Added mod metadata parsing — the launcher can now read mod name, version, supported loader, and other details directly from mod files.',
                    'zh-CN':
                        '新增 Mod 文件元数据解析：启动器可直接从模组文件中读取名称、版本、适用加载器等信息。',
                },
                {
                    'en-US':
                        'Installed mods in the instance content tab and the modpack content dialog now show bilingual "中文名 (English)" titles under the Simplified Chinese locale, and installed content can be searched in Chinese.',
                    'zh-CN':
                        '中文界面下, 实例内容页与整合包内容弹窗的已装模组现以「中文名 (英文名)」显示, 并支持用中文搜索已装内容。',
                },
                {
                    'en-US':
                        'Under the Simplified Chinese locale, newly downloaded mods, resource packs, shader packs and data packs are saved as "[中文名]original-name" when a Chinese name is known; unknown files keep their original names and exported modpacks always restore the original file names.',
                    'zh-CN':
                        '中文界面下, 新下载的模组、资源包、光影包和数据包会以「[中文名]原文件名」保存；查不到中文名时保持原样, 导出整合包时自动还原为原文件名。',
                },
                {
                    'en-US':
                        'Browsing the Discover Content page without searching now also shows bilingual "中文名 (English)" titles under the Simplified Chinese locale, for both Modrinth and CurseForge results.',
                    'zh-CN':
                        '中文界面下, 「发现内容」页直接浏览（不搜索）时也会显示「中文名 (英文名)」双语标题, Modrinth 与 CurseForge 结果均生效。',
                },
                {
                    'en-US':
                        'The game language now follows the launcher language on the first launch of an instance, including imported modpacks, using the correct language code for each game version; instances you already play keep your in-game choice.',
                    'zh-CN':
                        '游戏语言现在会在实例首次启动时自动跟随启动器语言（包括导入的整合包）, 并按游戏版本写入正确的语言代码；已游玩过的实例仍保留游戏内的语言设置。',
                },
                {
                    'en-US':
                        'The left sidebar now animates the active highlight sliding between pages when switching sections, matching the content type tabs.',
                    'zh-CN':
                        '左侧导航栏切换页面时, 选中高亮改为滑动过渡动画, 与顶部内容类型标签栏保持一致。',
                },
                {
                    'en-US':
                        'You can now write a custom system prompt for OpenAI-compatible translation services (Settings > Translation).',
                    'zh-CN': '现在可以在翻译设置中为 OpenAI 兼容服务编写自定义系统提示词。',
                },
                {
                    'en-US':
                        'Translation results now appear in staggered batches with a smooth floating animation.',
                    'zh-CN': '翻译结果现在以逐批浮动动画显示, 视觉体验更流畅。',
                },
                {
                    'en-US':
                        'Added a Windows option to use the high-performance GPU for the launcher and Java.',
                    'zh-CN': '新增 Windows 高性能显卡选项, 可用于启动器和 Java。',
                },
                {
                    'en-US':
                        'Added local Minecraft crash diagnosis and exportable diagnostic reports.',
                    'zh-CN': '新增本地 Minecraft 崩溃诊断和可导出的诊断报告。',
                },
                {
                    'en-US':
                        'Legacy (1.14 and below), April fools and snapshot versions of Minecraft can now be installed through instance creation.',
                    'zh-CN':
                        '现在可以通过创建实例安装 Minecraft 的旧版（1.14及以下）、愚人节版和快照版。',
                },
                {
                    'en-US': 'Forge, NeoForge, Fabric and Quilt icons will now be auto set.',
                    'zh-CN': 'Forge、NeoForge、Fabric 和 Quilt 的图标现在会自动设置。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Improved modpack import compatibility — more modpack formats are supported and edge cases are handled better, so more modpacks import successfully.',
                    'zh-CN':
                        '优化整合包导入兼容性：支持更多整合包格式, 能更好地处理各种特殊情况, 导入成功率更高。',
                },
                {
                    'en-US':
                        'Improved mod import compatibility — better detection and handling of different mod file types during the import process.',
                    'zh-CN': '优化模组导入兼容性：导入时能更准确地识别和处理不同类型的模组文件。',
                },
                {
                    'en-US':
                        'Java detection is now faster: it reads a metadata file in each installation to determine the version instead of launching a JVM for every candidate, reducing the delay of the first system scan.',
                    'zh-CN':
                        '加快 Java 检测：现在优先读取每个安装目录的元数据文件判断版本, 避免为每个候选启动 JVM, 减少首次扫描的耗时。',
                },
                {
                    'en-US':
                        'Downloading or launching an instance now scans the system for an already-installed Java of the required version before downloading a new runtime, reusing an existing installation instead of downloading a duplicate.',
                    'zh-CN':
                        '下载或启动实例时, 现在会先扫描本机是否已安装所需版本的 Java, 找到则复用, 仅在确实没有时才下载新的运行时, 避免重复下载。',
                },
                {
                    'en-US':
                        'Crash diagnostics now combine related logs and provide direct analysis and export actions.',
                    'zh-CN': '崩溃诊断现在会归集相关日志, 并提供直接分析和导出操作。',
                },
                {
                    'en-US':
                        'The log console and local crash diagnosis are now fully localized in English, Simplified Chinese, and Traditional Chinese.',
                    'zh-CN': '日志控制台与本地崩溃诊断现已完整支持英语、简体中文和繁体中文。',
                },
                {
                    'en-US':
                        'Empty log consoles now show Chinese startup guidance with a pink side-view axolotl illustration matching the launcher icon.',
                    'zh-CN':
                        '空日志控制台现在会显示中文启动提示, 以及贴近启动器图标的粉色美西螈侧视字符画。',
                },
                {
                    'en-US':
                        'Translation requests are now sent in batches (5 segments per batch) to reduce API overhead.',
                    'zh-CN': '翻译请求现在分批发送（每批5个段落）, 降低 API 调用频率。',
                },
                {
                    'en-US':
                        'Offline account creation now warns when a Chinese username may be incompatible with Minecraft 1.18 and newer.',
                    'zh-CN':
                        '创建离线账户时, 若使用中文用户名, 现在会提示其可能与 Minecraft 1.18 及以上版本不兼容。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed some account avatars appearing blank after the launcher starts until the account is selected.',
                    'zh-CN': '修复启动器启动后部分账号头像显示空白、需要切换账号才恢复的问题。',
                },
                {
                    'en-US':
                        'Improved large-file download throughput with parallel Range requests, safer retries, and redirect reuse.',
                    'zh-CN': '通过并行 Range 请求、安全重试和重定向复用提升大文件下载速度。',
                },
                {
                    'en-US':
                        'Fixed startup failures caused by conflicting Java discovery and onboarding database migrations.',
                    'zh-CN': '修复 Java 检测与新手引导数据库迁移冲突导致的启动失败。',
                },
                {
                    'en-US':
                        'Fixed the accent highlight outline on the Add skin button in the skin selector being clipped on some edges when the button was focused.',
                    'zh-CN':
                        '修复皮肤选择器「添加皮肤」按钮在聚焦时强调色高亮描边部分边缘被裁剪、显示不完整的问题。',
                },
                {
                    'en-US':
                        "Fixed database backups being written to Modrinth's directory; backups are now stored in the launcher's own data directory.",
                    'zh-CN':
                        '修复数据库备份被写入 Modrinth 目录的问题, 现在改为保存到启动器自己的应用数据目录。',
                },
                {
                    'en-US':
                        'Improved crash diagnosis when multiple instances fail close together.',
                    'zh-CN': '改进多个实例接连失败时的崩溃诊断。',
                },
                {
                    'en-US':
                        'Fixed early Java and loader failures leaving instances stuck while starting.',
                    'zh-CN': '修复 Java 或加载器早期失败时实例持续卡在启动中的问题。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.5.1',
        version: '1.5.1',
        publishedAt: '2026-07-23',
        title: {
            'en-US': 'Axolotl Launcher 1.5.1',
            'zh-CN': 'Axolotl Launcher 1.5.1',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Expanded Java detection to search JAVA_HOME sibling installations, common vendor locations, official Minecraft Launcher runtimes, and likely installation folders.',
                    'zh-CN':
                        '扩展 Java 自动检测范围, 现可搜索 JAVA_HOME 同级安装、常见发行版目录、Minecraft 官方启动器运行时及可能的安装目录。',
                },
                {
                    'en-US':
                        'Added automatic memory allocation that adapts to available RAM and installed mods each time an instance launches.',
                    'zh-CN':
                        '新增自动分配内存, 可在每次启动实例时根据可用内存和已安装模组动态调整。',
                },
                {
                    'en-US':
                        'Added a live memory allocation display and one-click memory optimization on Windows.',
                    'zh-CN': '新增实时内存分配展示, 并在 Windows 上提供一键内存优化。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Java detection now caches results, scans sources concurrently, and refreshes the installation list in the background.',
                    'zh-CN': 'Java 检测现在会缓存结果、并行扫描不同来源, 并在后台刷新安装列表。',
                },
                {
                    'en-US':
                        'The launcher now reuses an already detected Java runtime with the required version before downloading a new one.',
                    'zh-CN':
                        '启动实例缺少所需 Java 版本时, 现在会优先复用已检测到的同版本运行时, 再考虑下载新的运行时。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Improved memory usage reporting and automatic allocation accuracy on macOS.',
                    'zh-CN': '改进 macOS 上的内存占用显示和自动分配准确性。',
                },
                {
                    'en-US':
                        'Fixed Java detection for several Windows registry paths and nested Eclipse Adoptium installation entries.',
                    'zh-CN':
                        '修复部分 Windows 注册表路径及 Eclipse Adoptium 嵌套安装项无法检测 Java 的问题。',
                },
            ],
        },
    },

    {
        id: 'launcher-1.5.0',
        version: '1.5.0',
        publishedAt: '2026-07-23',
        title: {
            'en-US': 'Axolotl Launcher 1.5.0',
            'zh-CN': 'Axolotl Launcher 1.5.0',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added HMCL, PCL2, and PCL2CE launcher instance import — all instances are now discovered and imported directly from these launchers.',
                    'zh-CN':
                        '新增 HMCL、PCL2、PCL2CE 启动器实例导入支持, 可直接根据启动器解析出所有实例。',
                },
                {
                    'en-US':
                        'Added generic folder import — any directory containing a .minecraft folder can now be imported as an instance.',
                    'zh-CN': '新增通用文件夹导入功能, 可导入任意含 .minecraft 的目录。',
                },
                {
                    'en-US':
                        'Added "import as shared instance" support, optionally using symlinks instead of copying to save disk space.',
                    'zh-CN': '新增添加为共享实例功能：导入时可选软链接而非复制。',
                },
                {
                    'en-US':
                        'Added a confirmation dialog when deleting files from the file browser tab.',
                    'zh-CN': '补齐文件标签页删除时的确认弹窗。',
                },
                {
                    'en-US':
                        'Added OptiFine support — declared OptiFine in a modpack is automatically installed; standalone, or as a mod alongside other loaders.',
                    'zh-CN':
                        '新增 OptiFine 支持：整合包声明 OptiFine 时自动安装——单独存在时作为加载器。',
                },
                {
                    'en-US':
                        'Added drag-and-drop import: drop mods, resource packs, shader packs, world saves, schematics, and launcher instances directly onto the launcher for instant import.',
                    'zh-CN':
                        '新增拖放导入功能：直接拖入模组、资源包、光影包、存档、投影文件及启动器实例, 即可快速导入。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Optimised copy_dotminecraft_with_reporter: serial copies are now concurrent, reducing time complexity from O(n·t) to O(max(t)), and progress reporting has been improved.',
                    'zh-CN':
                        '优化 copy_dotminecraft_with_reporter：串行复制改为并发, 时间复杂度由 O(n·t) 降为 O(max(t)), 优化进度上报时机。',
                },
                {
                    'en-US': 'Updated shared instance indicators and warning hints for clarity.',
                    'zh-CN': '更新共享实例标识与警告提示。',
                },
                {
                    'en-US':
                        'Greatly improved modpack import compatibility — now handles CurseForge, MCBBS, HMCL, MultiMC, PCL launcher-bundled archives and various non-standard pack formats.',
                    'zh-CN':
                        '大大增强整合包导入兼容性, 兼容 CurseForge、MCBBS、HMCL、MultiMC、PCL 等导出的附带启动器的整合包以及各种不完全符合规范的整合包格式。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed world save import failing with "Invalid instance ID" error due to incorrect UUID parsing of local instance IDs.',
                    'zh-CN':
                        '修复世界存档导入时因实例 ID 的 local: 前缀被错误地当作 UUID 解析而导致的导入失败问题。',
                },
                {
                    'en-US':
                        'Fixed "[object Object]" being displayed in error notifications instead of the actual error message.',
                    'zh-CN': '修复错误通知中显示 "[object Object]" 而非真实错误信息的问题。',
                },
            ],
        },
    },

    {
        id: 'launcher-1.4.1',
        version: '1.4.1',
        publishedAt: '2026-07-23',
        title: {
            'en-US': 'Axolotl Launcher 1.4.1',
            'zh-CN': 'Axolotl Launcher 1.4.1',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Modpack imports now detect the archive format by content: CurseForge, MCBBS, HMCL, and MultiMC/Prism export packs, launcher-bundled archives, and zipped game folders can be imported alongside .mrpack files.',
                    'zh-CN':
                        '整合包导入现在按压缩包内容识别格式：除 .mrpack 外, 还支持 CurseForge、MCBBS、HMCL、MultiMC/Prism 导出包、附带启动器的整合包以及打包的游戏目录。',
                },
                {
                    'en-US':
                        'Added OptiFine support: modpacks declaring OptiFine install it automatically, standalone as the loader or as a mod alongside Forge/NeoForge.',
                    'zh-CN':
                        '新增 OptiFine 支持：声明了 OptiFine 的整合包会自动安装——单独存在时作为加载器, 与 Forge/NeoForge 共存时作为模组安装。',
                },
                {
                    'en-US':
                        'Added an appearance setting to limit the number of recent instances shown in the sidebar, with 0 showing all instances.',
                    'zh-CN':
                        '新增外观设置, 可限制侧边栏显示的最近实例数量, 设为 0 时显示全部实例。',
                },
                {
                    'en-US':
                        'Added custom accent colors with a preset palette, hue slider, hex input, and automatic light and dark theme variants.',
                    'zh-CN':
                        '新增自定义强调色, 支持预设色板、色相滑块、十六进制色号及自动生成浅色和深色主题变体。',
                },
            ],
            changed: [
                {
                    'en-US':
                        'Improved the update settings version history with clearer release cards and details.',
                    'zh-CN': '优化更新设置中的版本历史, 提供更清晰的发布卡片和详情展示。',
                },
                {
                    'en-US':
                        'The sidebar instance list now scrolls independently when it exceeds the available space.',
                    'zh-CN': '侧边栏实例列表超出可用空间时, 现在可以独立滚动。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed the quick instance switcher failing to render when the instance list could not be loaded.',
                    'zh-CN': '修复实例列表加载失败时快速实例切换器无法显示的问题。',
                },
                {
                    'en-US':
                        'Fixed local modpack installs appearing stuck at 100% and hanging when a Minecraft file download stops receiving data.',
                    'zh-CN':
                        '修复本地整合包安装在 100% 后看似卡住, 以及 Minecraft 文件下载停止接收数据时任务无法结束的问题。',
                },
                {
                    'en-US':
                        'Fixed the Minecraft download progress overshooting and pegging at 100% early after a download attempt was retried.',
                    'zh-CN': '修复下载重试后 Minecraft 资源下载进度虚高、提前钳制在 100% 的问题。',
                },
                {
                    'en-US':
                        'Modpack archives with GB18030 (GBK) encoded Chinese file names now extract correctly.',
                    'zh-CN': '使用 GB18030（GBK）编码中文文件名的整合包压缩包现在可以正确解压。',
                },
            ],
        },
    },
    {
        id: 'launcher-1.4.0',
        version: '1.4.0',
        publishedAt: '2026-07-23',
        title: {
            'en-US': 'Axolotl Launcher 1.4.0',
            'zh-CN': 'Axolotl Launcher 1.4.0',
        },
        changes: {
            added: [
                {
                    'en-US':
                        'Added categorized update announcements after app updates and a permanent release history in settings.',
                    'zh-CN': '新增应用更新后的分类公告弹窗, 以及设置中的永久版本历史记录。',
                },
                {
                    'en-US':
                        'Added a first-run onboarding guide that can also be replayed from settings.',
                    'zh-CN': '新增首次使用引导, 并支持从设置中重新播放。',
                },
            ],
            changed: [
                {
                    'en-US': 'Skipped-download warnings can now be collapsed.',
                    'zh-CN': '跳过下载模组的警告窗口现在可以被收起。',
                },
                {
                    'en-US':
                        'Launcher logs now rotate automatically at 10 MiB and keep up to five files.',
                    'zh-CN': '启动器日志现按 10 MiB 自动轮转并最多保留 5 个文件。',
                },
                {
                    'en-US':
                        'Modrinth request logs now retain the target, source, retry count, and a redacted URL.',
                    'zh-CN': 'Modrinth 请求日志现在保留目标、来源、重试次数和脱敏 URL。',
                },
                {
                    'en-US':
                        'Large error log exports now use streaming compression to reduce memory usage.',
                    'zh-CN': '错误日志导出现在使用流式压缩, 降低大日志导出时的内存占用。',
                },
                {
                    'en-US':
                        'WARN and ERROR logs now rotate before the 30 MiB boundary without splitting individual events.',
                    'zh-CN':
                        'WARN 和 ERROR 日志现在会在 30 MiB 边界内保持完整, 轮转时不会拆分单个事件。',
                },
                {
                    'en-US': 'Launcher logs older than three days are now removed automatically.',
                    'zh-CN': '启动器日志创建超过三天后现在会自动删除。',
                },
            ],
            fixed: [
                {
                    'en-US':
                        'Fixed skipped mods remaining in the list after manually installing them.',
                    'zh-CN': '修复手动安装跳过下载的模组后, 已跳过模组列表不会更新的问题。',
                },
                {
                    'en-US':
                        'Fixed duplicate download events causing complete installation states to be logged repeatedly.',
                    'zh-CN': '修复下载事件重复记录完整安装状态, 导致启动器日志快速膨胀的问题。',
                },
                {
                    'en-US':
                        'Fixed the Fabric/Modrinth content page watcher repeatedly writing the same map and getting stuck loading.',
                    'zh-CN':
                        '修复 Fabric/Modrinth 实例内容页 watcher 重复写入相同 Map, 触发递归更新并持续加载的问题。',
                },
            ],
            security: [
                {
                    'en-US':
                        'Temporary signatures in Modrinth request URLs are no longer written to logs.',
                    'zh-CN': 'Modrinth 请求 URL 中的临时签名不再写入日志。',
                },
            ],
        },
    },
]

export function getAnnouncementByVersion(version: string | null | undefined) {
    if (!version) return undefined
    return launcherAnnouncements.find((announcement) => announcement.version === version)
}

export function getAnnouncements(): readonly LauncherAnnouncement[] {
    return launcherAnnouncements
}

export function getLocalizedAnnouncementText(
    text: LocalizedAnnouncementText,
    locale: string,
): string {
    return locale === 'zh-CN' ? text['zh-CN'] : text['en-US']
}
