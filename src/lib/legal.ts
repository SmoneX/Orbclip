/** Bump this when the notice changes materially: a new version re-prompts on
 *  the next launch because `Settings.legalAcceptedVersion` no longer matches. */
export const LEGAL_VERSION = '1.5';
export const LEGAL_EFFECTIVE_DATE = '2026-12-25';
export const LEGAL_REPO_URL = 'https://github.com/SmoneX/Orbclip';

export interface LegalSection {
  title: string;
  body: string[];
}

/** Single source for the in-app full text. Keep the wording aligned with
 *  LICENSE / NOTICE: this states user obligations and risk allocation, it does
 *  not add restrictions to the Apache-2.0 license grant. */
export const LEGAL_SECTIONS: LegalSection[] = [
  {
    title: '1. 软件说明与数据',
    body: [
      'Orbclip 是一款在本机离线运行的截图工具，支持区域截取、标注、保存 PNG 与同名 JSON、复制到剪贴板、拖出到其他应用，以及在轮盘显示最近 20 张截图。本软件不提供录屏、文字识别、翻译、云存储、内容审核、自动脱敏或网络传输功能。',
      '开发者不收集、不存储、不传输你的截图；截图仅保存在本机图片目录（Windows 默认 Pictures\\Orbclip，Linux 默认 ~/Pictures/Orbclip）。轮盘 20 张只是显示上限，截图文件不会自动删除，直到你手动清理。配置写入本机应用配置目录的 settings.json（Windows：%APPDATA%\\app.orbclip.desktop\\settings.json；Linux：~/.config/app.orbclip.desktop/settings.json），其中包含本机保存路径；开机自启仅在当前用户下写入一个自启项（Windows 为注册表 Run 项，Linux 为 ~/.config/autostart/orbclip.desktop）。',
      '应用运行时不发起网络请求，断网可正常使用；本项目仅提供源码，不提供预编译安装包或二进制；若你自行构建 Windows 安装程序，缺少 WebView2 时可能从微软下载运行时；Linux 所需 WebKitGTK 等组件由系统包管理器提供。取消截图不会落盘。卸载通常不会删除截图和 settings.json，建议卸载前先关闭开机自启。'
    ]
  },
  {
    title: '2. 合法使用',
    body: [
      '请遵守法律法规和所在单位的规定，只截取你有权处理的内容：未经他人同意，不得截取、保存或传播他人的肖像、私密空间、聊天记录，以及身份证件、金融、医疗、行踪等敏感信息；不得用于偷拍、隐蔽监控、伪造证据、侵犯著作权、泄露商业秘密或国家秘密；不得在涉密信息系统或涉密设备上使用。',
      '在课堂、会议、医疗、办公等场景截取含他人信息的画面，应遵守现场规定并取得必要授权；单位用于员工管理的，应依法告知并具备合法性基础。未成年人应在监护人指导下使用。'
    ]
  },
  {
    title: '3. 第三方与风险',
    body: [
      '截图可能包含他人个人信息或未公开内容，相关权利与授权由你确认。开启自动复制后，截图会进入系统剪贴板，其他应用、剪贴板历史或云同步可能读取留存。',
      '将截图拖出、粘贴或上传到 AI 服务、即时通讯、网盘、邮件等第三方后，内容由该第三方按其条款处理，开发者无法控制；请自行确认合规（包括向境外服务上传）。截图目录若位于网盘或同步目录，文件可能被自动上传。',
      '标注、裁剪和马赛克均为有损处理，截图仍可被编辑，本软件不保证脱敏效果或证据效力；如同名 JSON、文件名中的截图时间或 settings.json 中的路径涉及隐私，分享前请一并检查。'
    ]
  },
  {
    title: '4. 无担保与责任',
    body: [
      '本软件按「现状」提供，不附带任何明示或默示的担保。受系统、显卡驱动、缩放、多显示器和第三方软件影响，截图结果可能与屏幕显示存在差异；本软件不保证无错误、不中断或不丢失数据。',
      '在法律允许的最大范围内，作者、贡献者和分发者不对因使用或无法使用本软件产生的间接、附带、特殊或惩罚性损失承担责任；依法不得排除或限制的责任（如故意或重大过失造成的人身、财产损害及消费者法定权利）不受影响。若本声明与 Apache-2.0 冲突，以许可证为准。'
    ]
  },
  {
    title: '5. 开源许可与名称',
    body: [
      '本软件以 Apache-2.0 许可开源；LICENSE 与 NOTICE 是许可与第三方组件信息的正式文本，完整第三方许可证见项目仓库中的 THIRD-PARTY-LICENSES.md。本声明不改变许可证授予你的权利。',
      '本声明适用于本项目官方发布的源码、安装包或二进制（如有）；第三方修改版、分支或重新打包版本由其发布者自行负责。修改版不得使用 “Orbclip” 名称、图标或发布渠道暗示其获得官方认可。',
      '“Orbclip”名称与剪刀图标为项目标识（当前以 ™ 标注，尚未完成商标注册），Apache-2.0 第 6 条不授予商标权；文中其他商标归其权利人所有。'
    ]
  },
  {
    title: '6. 变更与联系',
    body: [
      '本声明可能随版本更新，重大变更会在更新后的首次启动时重新提示；你对某版本的接受记录（版本号与时间）保存在本机设置中。',
      `如对声明有疑问，或认为本软件被用于侵权、违法用途，可通过项目仓库 ${LEGAL_REPO_URL} 的 Issue 或发布页反馈（仓库公开前可通过发放渠道联系维护者）。隐私说明见 PRIVACY.md；安全漏洞请按 SECURITY.md 私下报告，不要在公开 Issue 中披露细节。`
    ]
  }
];
