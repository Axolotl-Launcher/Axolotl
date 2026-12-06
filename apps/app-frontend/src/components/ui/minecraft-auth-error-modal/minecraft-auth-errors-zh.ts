// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

const translations: Record<string, string> = {
    'Your saved Microsoft sign-in token has expired or was revoked, so Axolotl Launcher cannot refresh your Minecraft session.':
        '已保存的 Microsoft 登录令牌已过期或被撤销，因此 Axolotl Launcher 无法刷新你的 Minecraft 会话。',
    'Sign out of the affected Minecraft account in Axolotl Launcher':
        '在 Axolotl Launcher 中退出受影响的 Minecraft 账号',
    'Sign in to the account again': '重新登录该账号',
    'Once the new sign-in finishes, try launching Minecraft again':
        '完成重新登录后，再次尝试启动 Minecraft',
    'Xbox services rejected the first sign-in response. This is most often caused by your system clock or time zone being out of sync.':
        'Xbox 服务拒绝了首次登录响应。这通常是因为系统时间或时区不同步。',
    'Open your system date and time settings': '打开系统的日期和时间设置',
    'Turn on automatic time zone and automatic time, if available':
        '如果系统支持，请开启自动设置时区和自动设置时间',
    'Use the sync option in your system settings to synchronize the clock':
        '使用系统设置中的同步选项校准时钟',
    'Restart Axolotl Launcher': '重启 Axolotl Launcher',
    'Try signing in again': '再次尝试登录',
    'Microsoft or Minecraft temporarily blocked the sign-in request because there were too many recent attempts.':
        '由于短时间内尝试次数过多，Microsoft 或 Minecraft 暂时限制了此次登录请求。',
    'Wait about an hour before trying again': '等待约一小时后再试',
    'Restart Axolotl Launcher after waiting': '等待后重启 Axolotl Launcher',
    'Try signing in once more': '再次尝试登录',
    'If the same message appears, wait longer before retrying so the temporary limit can clear':
        '如果仍出现相同提示，请延长等待时间后再试，以便临时限制解除',
    "Minecraft's authentication service is returning a server error, so Axolotl Launcher cannot finish signing you in right now.":
        'Minecraft 身份验证服务返回了服务器错误，Axolotl Launcher 目前无法完成登录。',
    'Wait a few minutes and try signing in again': '等待几分钟后再次尝试登录',
    'Check <a href="https://support.xbox.com/xbox-live-status">Xbox Status</a> for current service issues':
        '在 <a href="https://support.xbox.com/xbox-live-status">Xbox 服务状态</a>中查看当前是否存在服务故障',
    'Try signing in with the <a href="https://www.minecraft.net/en-us/download">official Minecraft Launcher</a> to confirm whether Minecraft sign-in is also affected there':
        '尝试使用<a href="https://www.minecraft.net/en-us/download">官方 Minecraft 启动器</a>登录，确认官方启动器是否也受到影响',
    'If the service is healthy and this keeps happening, contact support with the debug information below':
        '如果服务状态正常但问题持续存在，请携带下方调试信息联系支持',
    'Minecraft services could not return a Java Edition profile for this account. This most often happens when the game was purchased recently, the Java profile has not finished being created, or the wrong Microsoft account is being used.':
        'Minecraft 服务无法返回此账号的 Java 版档案。常见原因是刚购买游戏、Java 版档案尚未创建完成，或登录了错误的 Microsoft 账号。',
    'Sign in with the <a href="https://www.minecraft.net/en-us/download">official Minecraft Launcher</a>':
        '使用<a href="https://www.minecraft.net/en-us/download">官方 Minecraft 启动器</a>登录',
    'Launch Minecraft: Java Edition once from the official launcher':
        '通过官方启动器至少启动一次 Minecraft：Java 版',
    'Wait up to an hour if the purchase or profile setup was recent':
        '如果刚购买游戏或刚设置档案，请等待最多一小时',
    'Make sure you are using the Microsoft account that owns Minecraft. Visit <a href="https://github.com/Mystic-Stars/Axolotl/issues">Axolotl support</a> for help':
        '确认当前使用的是拥有 Minecraft 的 Microsoft 账号。如需帮助，请访问 <a href="https://github.com/Mystic-Stars/Axolotl/issues">Axolotl 支持</a>',
    'Try signing in to Axolotl Launcher again': '再次尝试登录 Axolotl Launcher',
    'Axolotl Launcher could not connect to a Microsoft, Xbox, or Minecraft service needed for sign-in. This is usually caused by a local network, DNS, proxy, firewall, hosts file, VPN, or antivirus issue.':
        'Axolotl Launcher 无法连接登录所需的 Microsoft、Xbox 或 Minecraft 服务。通常是本地网络、DNS、代理、防火墙、hosts 文件、VPN 或杀毒软件导致的。',
    'Restart Axolotl Launcher and try signing in again': '重启 Axolotl Launcher，然后再次尝试登录',
    'Check that your internet connection is working': '检查网络连接是否正常',
    'Allow Axolotl Launcher through your firewall, antivirus, proxy, VPN, and hosts file rules':
        '在防火墙、杀毒软件、代理、VPN 和 hosts 文件规则中允许 Axolotl Launcher 通行',
    'Try a different network or temporarily disable VPN/proxy software if you use one':
        '尝试更换网络；如果正在使用 VPN 或代理软件，请暂时关闭后再试',
    'If routing or DNS is the issue, a service like Cloudflare WARP can sometimes help':
        '如果问题来自路由或 DNS，可以尝试使用 Cloudflare WARP 等服务',
    'Your Minecraft/Xbox Live account requires age verification to comply with UK regulations. You must complete this before signing in.':
        '根据英国法规，你的 Minecraft/Xbox Live 账号需要完成年龄验证，验证完成后才能登录。',
    'Go to the <a href="https://www.minecraft.net/en-us/login">Minecraft Login</a> page and sign in':
        '前往 <a href="https://www.minecraft.net/en-us/login">Minecraft 登录</a>页面并登录',
    'Follow the instructions to verify your age': '按照页面提示完成年龄验证',
    'Once verified, try signing in again': '验证完成后再次尝试登录',
    'For additional help, visit <a href="https://support.xbox.com/en-GB/help/family-online-safety/online-safety/UK-age-verification">UK age verification on Xbox</a>':
        '如需更多帮助，请参阅 <a href="https://support.xbox.com/en-GB/help/family-online-safety/online-safety/UK-age-verification">Xbox 英国年龄验证</a>',
    "This account doesn't have an Xbox profile set up or doesn't own Minecraft.":
        '此账号尚未设置 Xbox 档案，或未拥有 Minecraft。',
    'Make sure Minecraft is purchased on this account': '确认此账号已经购买 Minecraft',
    'Visit <a href="https://www.minecraft.net/en-us/login">Minecraft Login</a> and sign in':
        '访问 <a href="https://www.minecraft.net/en-us/login">Minecraft 登录</a>页面并登录',
    'Complete Xbox profile setup if prompted': '如果出现提示，请完成 Xbox 档案设置',
    'Once finished, try signing in again': '完成后再次尝试登录',
    "Xbox Live isn't available in your region, so sign-in is blocked.":
        '你所在的地区不支持 Xbox Live，因此登录被阻止。',
    'Xbox services must be supported in your country before you can sign in':
        '只有所在国家或地区支持 Xbox 服务时才能登录',
    'Check <a href="https://www.xbox.com/en-US/regions">Xbox Availability</a> for supported regions':
        '在 <a href="https://www.xbox.com/en-US/regions">Xbox 可用地区</a>中查看支持范围',
    'This account requires adult verification under South Korean regulations.':
        '根据韩国法规，此账号需要完成成年人验证。',
    'Visit <a href="https://www.xbox.com">Xbox</a> and sign in':
        '访问 <a href="https://www.xbox.com">Xbox</a> 并登录',
    'Complete the identity verification process': '完成身份验证流程',
    'This account is underage and not linked to a Microsoft family group.':
        '此账号为未成年账号，且尚未加入 Microsoft 家庭组。',
    'Review the <a href="https://help.minecraft.net/hc/en-us/articles/4408968616077">Family Setup Guide</a>':
        '查看<a href="https://help.minecraft.net/hc/en-us/articles/4408968616077">家庭组设置指南</a>',
    'Join or create a family group as instructed': '按照指南加入或创建家庭组',
    'This account was suspended for violating Xbox Community Standards.':
        '此账号因违反 Xbox 社区准则而被暂停。',
    'Visit <a href="https://support.xbox.com">Xbox Support</a> and review the enforcement details':
        '访问 <a href="https://support.xbox.com">Xbox 支持</a>并查看处罚详情',
    'Submit an appeal if one is available': '如果可以申诉，请提交申诉',
    "This account is restricted and doesn't have permission to play online.":
        '此账号受到限制，没有进行在线游戏的权限。',
    'Have a guardian sign in to <a href="https://account.microsoft.com/family/">Microsoft Family</a>':
        '请监护人登录 <a href="https://account.microsoft.com/family/">Microsoft 家庭</a>',
    'Update online play permissions': '更新在线游戏权限',
    "This account hasn't accepted Xbox's Terms of Service.": '此账号尚未接受 Xbox 服务条款。',
    'Accept the Terms if prompted': '如果出现提示，请接受相关条款',
    'Xbox services rejected the request to authorize this account for Minecraft services, but did not return a specific account restriction that Axolotl Launcher recognizes.':
        'Xbox 服务拒绝授权此账号访问 Minecraft 服务，但未返回 Axolotl Launcher 能识别的具体账号限制。',
    'Complete any prompts shown by Microsoft, Xbox, or Minecraft':
        '完成 Microsoft、Xbox 或 Minecraft 显示的所有提示步骤',
    'If the official launcher also fails, follow the error shown there or contact Xbox Support':
        '如果官方启动器也无法登录，请按照其中显示的错误处理，或联系 Xbox 支持',
}

export function translateMinecraftAuthErrorText(text: string, locale: string): string {
    return locale === 'zh-CN' ? (translations[text] ?? text) : text
}
