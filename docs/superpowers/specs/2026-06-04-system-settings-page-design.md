# 【系统设置】友好配置页 — 设计文档

- 日期：2026-06-04
- 状态：已与用户确认（待复核 spec）
- 关联：把「系统管理 → 系统参数」中已有的键值配置，整理成一个面向普通管理员的友好设置页，参照 QQ 音乐 / 网易云音乐设置页风格。

## 1. 背景与目标

现状 [oa-web/src/pages/system/Configs.vue](../../../oa-web/src/pages/system/Configs.vue) 把系统参数以「分组 Tab + 全部参数表格」呈现，每一项都会显示参数键（如 `sys.brand.logo`）。对普通管理员而言，参数键 / 编码 / 编号形同乱码，体验不友好。

目标：新增一个**友好的【系统设置】页**，要求：

1. **不露参数键**：只呈现"友好标签 + 说明 + 控件"，看不到 `sys.xxx` 这类键名。
2. **开关量做成拨动开关**：所有 `0/1` 布尔参数用拨动开关（el-switch）。
3. **图片上传**：企业 Logo、登录页背景用图片上传（带预览），不再让用户手填 URL。
4. **办公时间用时段选择器**：`09:00-18:00` 用时间范围选择器，不再手填字符串。
5. **同步初始化向导**：[InitWizard.vue](../../../oa-web/src/components/system/InitWizard.vue) 的对应字段同款升级（图片上传 / 时段选择器），与设置页口径一致。

## 2. 关键决策（已与用户确认）

| 决策点 | 选择 | 理由 |
|---|---|---|
| 页面布局 | **B：单页滚动 + 分组卡片 + 左侧锚点跳转** | 一眼看全、改完一次性保存；对照样稿已确认 |
| 图片存取 | **后端公开图片端点** | 登录页是公开页、不带 token，需有"内联、免鉴权"的取图路；不撑大品牌响应体 |
| 旧「系统参数」页 | **保留作「高级」入口** | 新页管日常配置；旧页留给加任意键 / 查全部键值，两者读写同一份 `sys_config` |
| 菜单入口 | **「系统管理」下新增「系统设置」** | 与字典/参数/日志/权限并列，契合现有信息架构 |
| 图片落地 | **登录页 + 顶栏都接入** | 否则上传的图无处显示；上传才有意义 |

## 3. 现状梳理（承重事实，已核验）

**参数全集（13 项，源自迁移种子）**，全部 `config_key LIKE 'sys.%'`：

- 品牌：`sys.app.name`、`sys.brand.logo`、`sys.brand.loginBg`、`sys.brand.copyright`
- 办公：`sys.office.time`、`sys.office.timezone`
- 安全：`sys.login.captcha`、`sys.password.minLen`、`sys.password.requireUpper`、`sys.password.requireLower`、`sys.password.requireDigit`、`sys.password.requireSpecial`
- 区域：`sys.i18n.locales`

**已核验的承重事实**：

1. `GET /api/v1/system/branding`（公开，无需 token）→ [repo.rs:387 `brand_config()`](../../../oa-server/crates/oa-system/src/sysmgmt/repo.rs) 返回**所有** `sys.%` 键值。
   → 登录页可不带 token 读到 `sys.brand.logo` / `sys.brand.loginBg`，**消费图片这条路走得通，无需改后端读取逻辑**。
2. 批量保存 `PUT /api/v1/system/configs/batch`（[handler.rs `batch_configs`](../../../oa-server/crates/oa-system/src/sysmgmt/handler.rs)）需 `system.config.edit` 权限——现有 Configs.vue 已在用，管理员具备。
3. 文件上传 `POST /api/v1/files`（[oa-file/src/lib.rs](../../../oa-server/crates/oa-file/src/lib.rs)）需 `file.upload` 权限；下载端点要 `AuthUser` 且 `Content-Disposition: attachment`（强制下载、要鉴权）——**故不能直接用于登录页 `<img>`**，这正是要新增公开图片端点的原因。
4. 文件路由 `/files/*` 直接挂在 `api_v1` 下、**无全局 auth 层**，鉴权靠各 handler 的 `AuthUser` extractor → 新增一个**不带 `AuthUser`** 的 handler 即为公开端点。

## 4. 架构与数据流

```
┌─ SystemSettings.vue (新, 前端 schema 驱动) ─────────────────┐
│  读: systemApi.listConfigs() → 按 SETTINGS_SCHEMA 回填控件   │
│  存: 收集所有值 → systemApi.batchConfigs() 一次性批量写       │
│       → app.setBranding(getBranding()) 刷新全局品牌          │
│  控件: 文本/数字框、el-switch、el-time-picker(is-range)、     │
│        el-select、ImageUpload(新)                            │
└──────────────┬──────────────────────────────────────────────┘
               │ Logo/背景: ImageUpload 上传
               ▼
   POST /files?bizType=branding (鉴权, file.upload) → {id}
               │ 前端存 config 值 = "/api/v1/files/branding/{id}"
               ▼
   ┌─ 后端新增公开端点 (oa-file) ──────────────────────────────┐
   │  GET /api/v1/files/branding/:id  (无 AuthUser, 公开)        │
   │  WHERE id=? AND biz_type='branding' AND mime LIKE 'image/%'│
   │  内联返回(Content-Type: image/*, 不设 attachment) + 缓存    │
   └────────────────────────────────────────────────────────────┘
               ▲
               │ <img src> / background-image (公开, 无 token)
   登录页 login/index.vue · 顶栏 AppHeader.vue 直接消费
```

## 5. 详细设计

### 5.1 设置 schema（参数 ↔ 控件映射）

前端定义一份常量（建议放 `oa-web/src/config/settingsSchema.ts`，供设置页与向导共享），描述每项的分组、友好标签、说明、控件类型。**不在 schema 中的键不在友好页显示**（落到高级页）。

| 分组 | 参数键 | 友好标签 | 控件 | 备注 |
|---|---|---|---|---|
| 品牌形象 | sys.app.name | 系统名称 | input | |
| | sys.brand.logo | 企业 Logo | **ImageUpload** | 方形预览 |
| | sys.brand.loginBg | 登录页背景 | **ImageUpload** | 宽幅预览 |
| | sys.brand.copyright | 版权信息 | input | |
| 办公规则 | sys.office.time | 办公时间 | **time-picker is-range** | 存 `HH:mm-HH:mm` |
| | sys.office.timezone | 时区 | select | 常用 IANA 列表 + 允许自定义 |
| 安全策略 | sys.login.captcha | 登录验证码 | **switch** | active=`1` inactive=`0` |
| | sys.password.minLen | 密码最小长度 | input-number | 4–64 |
| | sys.password.requireUpper | 密码需含大写字母 | **switch** | |
| | sys.password.requireLower | 密码需含小写字母 | **switch** | |
| | sys.password.requireDigit | 密码需含数字 | **switch** | |
| | sys.password.requireSpecial | 密码需含特殊字符 | **switch** | |
| 区域语言 | sys.i18n.locales | 语言包 | select multiple | 存逗号分隔，预设 zh-CN/en 等 |

值的存取约定：所有 `config_value` 都是字符串。switch 存 `"1"`/`"0"`；time-range 存 `"09:00-18:00"`；locales 存 `"zh-CN,en"`；图片存公开 URL 字符串。

### 5.2 后端公开图片端点（oa-file）

在 [oa-file/src/lib.rs](../../../oa-server/crates/oa-file/src/lib.rs) 的 `attachment_router` 增一条路由 + 一个 handler：

```rust
// 路由（与现有 download 并列；本条无 AuthUser，公开）
.route("/branding/:id", get(view_branding))

/// 公开只读：仅服务 biz_type='branding' 的图片附件，内联返回，
/// 供登录页/顶栏 <img> 与 CSS 背景直接取（登录页不带 token）。
async fn view_branding(State(st): State<FileState>, Path(id): Path<i64>) -> AppResult<Response> {
    let row = sqlx::query_as::<_, AttachmentRow>(&format!(
        "SELECT {ATTACH_COLS} FROM sys_attachment WHERE id = ? AND biz_type = 'branding'"
    ))
    .bind(id).fetch_optional(&st.pool).await?
    .ok_or_else(|| AppError::NotFound("品牌图片不存在".into()))?;

    let mime = row.mime.clone().unwrap_or_default();
    if !mime.starts_with("image/") {            // 防御：仅放行图片
        return Err(AppError::NotFound("非图片资源".into()));
    }
    let bytes = st.store.get(&row.storage_key).await?;
    Response::builder()
        .header(header::CONTENT_TYPE, mime)
        .header(header::CACHE_CONTROL, "public, max-age=86400")
        // 不设 Content-Disposition: attachment → 浏览器内联渲染
        .body(Body::from(bytes))
        .map_err(|e| AppError::Internal(format!("构造图片响应失败: {e}")))
}
```

**安全闸（三重，实现时过 security-reviewer）**：
- 仅 `biz_type = 'branding'`：非品牌附件一律 404，杜绝越权读公文扫描件/用印件等（防 IDOR）。
- 仅 `mime` 为 `image/*`：即便误标 branding 的非图片也不外泄。
- 内联但不可注入：仅回 `Content-Type`/`Cache-Control`，不回 `Content-Disposition` 文件名。
- 端点只读，无副作用；上传/删除仍走鉴权端点。

### 5.3 单图上传组件 ImageUpload.vue（新）

通用"单张图片上传 + 预览 + 清除"组件，设置页与向导共用。

- props：`modelValue`（当前值，公开 URL 字符串）、`shape`（`square`/`wide`）、`maxKb`（默认 1024，超限提示压缩/换图）、`tip`。
- 行为：点击 → 选图（accept=image/*）→ 校验类型与大小 → `fileApi.upload(file, 'branding')` 拿 `id` → 置 `modelValue = "/api/v1/files/branding/" + id` → `emit('update:modelValue')`。
- 预览：`modelValue` 非空即作 `<img src>` 渲染（兼容历史手填的外链 URL）；提供「更换」「清除」（清除置空 → 回退内置默认）。
- 复用现有 [fileApi.upload](../../../oa-web/src/api/file.ts)，无需新 API。

### 5.4 SystemSettings.vue（新页面）

- 布局 B：左侧 `el-anchor`（或自绘 sticky 锚点）四个分组；右侧四张 `el-card`，每张含若干"设置行"。
- 设置行：左 = 友好标签 + 灰色小字说明；右 = 控件。**不渲染参数键**。
- 底部 sticky 操作条：「保存设置」「重置」。保存 = 收集所有 schema 字段当前值 → `systemApi.batchConfigs(items)` 一次写 → 成功后 `app.setBranding(await systemApi.getBranding())` 让系统名/Logo 立即生效。
- 加载：`systemApi.listConfigs()` → 按 key 映射进各控件的响应式 model；缺失键给 schema 默认值。

### 5.5 图片落地（消费）

- 顶栏 [AppHeader.vue](../../../oa-web/src/components/AppHeader.vue)：从 `app.branding['sys.brand.logo']` 取值，非空则渲染 `<img class="brand-logo">`，否则保持现状（文字/内置图标）。
- 登录页 [login/index.vue](../../../oa-web/src/pages/login/index.vue)：`getBranding()` 已拉到 logo/loginBg；logo 非空显示图片；loginBg 非空设为登录页背景（`background-image`），否则保留默认极光渐变。

### 5.6 初始化向导同步（InitWizard.vue）

- Step1 品牌：`logo`、`loginBg` 从 `el-input`(URL) → `ImageUpload`。
- Step2 办公：`officeTime` → `el-time-picker is-range`（存 `HH:mm-HH:mm`）；`timezone` → `el-select`。
- 保存逻辑（`batchConfigs` + `setBranding`）不变；确认步的描述同步。
- 向导范围保持现状（品牌/办公/区域三步 + 确认；不纳入密码策略）。

### 5.7 旧页 / 菜单 / 路由

- [Configs.vue](../../../oa-web/src/pages/system/Configs.vue)：页内标题与菜单名改为「系统参数（高级）」，功能不动（仍可加任意键）。
- [router/index.ts](../../../oa-web/src/router/index.ts)：新增 `system/settings` → `SystemSettings.vue`，`meta.title='系统设置'`。
- [config/menu.ts](../../../oa-web/src/config/menu.ts)：「系统管理」children 顶部插入「系统设置」（`/system/settings`，`perm: 'org.role.view'` 与同组一致；保存动作受后端 `system.config.edit` 兜底）。

## 6. 文件清单

**新增**：
- `oa-web/src/pages/system/SystemSettings.vue`
- `oa-web/src/components/common/ImageUpload.vue`
- `oa-web/src/config/settingsSchema.ts`

**改动**：
- `oa-server/crates/oa-file/src/lib.rs`（+1 公开路由 +1 handler）
- `oa-web/src/components/system/InitWizard.vue`（控件升级）
- `oa-web/src/components/AppHeader.vue`（logo 落地）
- `oa-web/src/pages/login/index.vue`（logo/背景落地）
- `oa-web/src/pages/system/Configs.vue`（标题改「高级」）
- `oa-web/src/router/index.ts`、`oa-web/src/config/menu.ts`（路由 + 菜单）
- `oa-web/src/api/system.ts`（如需补类型；现有 API 基本够用）
- `scripts/oa-dev.sh` smoke 段 + README（断言 + 计数）

## 7. 测试与冒烟

- 冒烟新增断言：①新路由 `/system/settings` 可达（前端构建产物含该 chunk / 页面挂载）；②公开图片端点 `GET /api/v1/files/branding/{非branding id}` 返回 404（越权防护）；③`GET /api/v1/files/branding/{已上传 branding 图 id}` 返回 `200 + image/*`。
- 同步更新 `oa-dev.sh` smoke 计数与 README 中的 `NNN/0` 字样（CI 有自引用断言）。
- `cargo fmt`（后端改动后必跑，CI `--check` 红线）。
- 前端 `pnpm build`（`vue-tsc` 类型检查）。
- 后端公开端点过一遍 security-reviewer 子代理。

## 8. 非目标 / 范围外

- 不重构旧 Configs.vue 的内部逻辑（仅改标题/入口名）。
- 不引入云存储适配器（仍走本地磁盘 FileStore）。
- 不做图片裁剪 / 多尺寸 / CDN；仅上传原图 + 大小校验。
- 不改密码策略的后端校验逻辑（仅把开关搬上友好页）。
- 不改 `/system/branding` 已有的"返回全部 sys.* "行为。

## 9. 风险与缓解

| 风险 | 缓解 |
|---|---|
| 公开图片端点被枚举 id 越权读其他附件 | `biz_type='branding'` + `image/*` 双重过滤；只读；过 security-reviewer |
| 管理员无 `file.upload` 权限导致上传失败 | 实现时核验管理员角色含 `file.upload`（super_admin 直通）；缺则补授予或在迁移 seed |
| 背景图过大拖慢登录页 | ImageUpload 限制大小（默认 ≤1MB）+ 后端 `max_size_mb` 兜底；端点加 `Cache-Control` |
| 历史手填的外链 URL 值 | ImageUpload 预览兼容任意 URL 字符串，不破坏旧值 |
| smoke 自引用计数漂移 | 改断言数时同步 README 与脚本注释（CLAUDE.md 既有纪律）|
