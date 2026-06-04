# 登录验证码 + 密码规则前端对齐 — 设计文档

- **日期**:2026-06-04
- **状态**:设计已通过评审,待实现
- **范围**:`oa-server`(crate `oa-auth`) + `oa-web`
- **关联**:系统设置「安全策略」(`sys.login.captcha` / `sys.password.*`)

---

## 1. 背景与问题

系统设置「安全策略」页已经能配置「登录验证码」开关与多条密码复杂度规则,但两者都没在产品里真正落地:

### 问题①:登录验证码开关形同虚设

| 环节 | 现状 | 证据 |
|---|---|---|
| 前端开关 `sys.login.captcha` | ✅ 有 | `oa-web/src/config/settingsSchema.ts:46` |
| 参数存库 | ✅ 有 | `oa-server/migrations/20260601110000_sys_dict_config.sql:74` |
| 后端验证码生成接口 | ❌ 无 | 全项目零实现 |
| `LoginRequest` 含验证码字段 | ❌ 无 | `oa-server/crates/oa-auth/src/service.rs:11-18` |
| 登录逻辑读开关 + 校验验证码 | ❌ 无 | `oa-server/crates/oa-auth/src/service.rs`(login 验密码后直接发 token) |
| 前端登录页验证码输入框 | ❌ 无 | `oa-web/src/pages/login/index.vue`(只有账号/密码) |

**根因**:验证码功能从生成、传值到校验整条链路均缺失,开关只是写进数据库的死值。

### 问题②:密码规则前端未对齐

后端校验完整(`oa-server/crates/oa-common/src/password_policy.rs:56-73`),并已提供 `GET /system/password-policy` 返回规则与人话描述;个人资料改密页(`Profile.vue`)已动态对接。唯独**用户管理页**两处密码框掉队:

| 表单 | placeholder | 校验规则 | 复杂度校验 |
|---|---|---|---|
| 新建用户密码 `Users.vue:347` | 写死 `≥ 6 位` | 写死 `min:6` | ❌ 无 |
| 重置密码 `Users.vue:459` | 写死 `≥ 6 位` | 写死 `min:6` | ❌ 无 |
| 个人改密(参考) `Profile.vue` | ✅ 动态 | ✅ 动态(仅长度) | ⚠️ 未校验复杂度 |

**根因**:`Users.vue` 两处密码框未调用密码策略接口,硬编码 `≥ 6 位`,且前端最小长度 6 < 后端默认 8,口径不一致。

---

## 2. 目标与非目标

### 目标

1. 「登录验证码」开关开启后,登录**必须**通过验证码校验(后端强制);关闭则行为不变。
2. 验证码采用 **SVG 字符 + 无状态 HMAC token**,**零新依赖**(规避 `cargo audit --deny warnings` 红线)。
3. 用户管理页「新建用户」「重置密码」两处密码框的 placeholder 与前端校验,动态对齐后端密码策略;并统一升级个人改密页做完整复杂度校验。
4. 补 `oa-auth` 验证码相关 Rust 单测;smoke 不被破坏。

### 非目标(YAGNI)

- ❌ 滑块/行为验证码、第三方验证码服务。
- ❌ 「登录失败 N 次才触发验证码」的渐进策略——按产品原意:**开关一开,每次都要**。
- ❌ 验证码严格一次性(nonce 黑名单);靠短过期 + 前端刷新缓解(见 §8)。
- ❌ 引入任何新 crate / npm 依赖。
- ❌ 改动后端密码策略逻辑(已完善,前端单向对齐)。

---

## 3. 设计详情

### 3.1 后端:验证码(crate `oa-auth`)

#### 3.1.1 新增 SVG 生成模块 `oa-auth/src/captcha.rs`

- 纯函数 `generate() -> (code: String, svg: String)`:
  - **字符集**:`ABCDEFGHJKMNPQRSTUVWXYZ23456789`(大写去掉 `I/O/L`,数字去掉 `0/1`,避免孪生易混)。
  - **长度**:4 位。
  - **SVG**:固定视窗(约 `120x40`),每个字符随机颜色(中低明度,保证可读)、随机旋转(±25°)与基线位移;叠加 2~3 条随机贝塞尔/折线干扰线 + 若干噪点圆。随机源用 crate 已依赖的 `rand`。
  - 返回的 `code` 已**规整为小写**,作为校验基准。
- `#[cfg(test)]` 单测:`generate()` 返回 4 位、字符均落在字符集内、SVG 含 `<svg` 根。

#### 3.1.2 无状态 token(复用 JWT 体系 + keyed 摘要)

- 现有 `Claims`(`jwt.rs`)为 access/refresh 定制(`uid/typ/jti/tv` 均必填),**不复用**;新增独立的 `CaptchaClaims { sub: "captcha", digest, iat, exp }`。
- **⚠️ 答案绝不入 token(安全要点)**:JWT payload 仅签名、**不加密**(base64 明文可读)。故 token 内**只存答案的 keyed SHA-256 摘要** `digest = hex(sha256(jwt_secret ‖ ":" ‖ answer_lower))`(`captcha::digest`),明文答案永不出现。攻击者即便 base64 解出 payload 也只得不可逆摘要;无 secret 无法逆推或离线暴力(答案空间虽仅 ~92 万,缺 key 仍无法计算)。
- `JwtTokenProvider` 额外持有原始 `secret: Vec<u8>`(仅供摘要),并新增:
  - `sign_captcha(code) -> Result<String, JwtError>`:claims 存 `digest`,`exp = now + 120s`,HS256。
  - `verify_captcha(token, input) -> Result<bool, JwtError>`:`decode`(leeway 收紧到 5s)验签 + 验 exp(失败 `Err`);再比对 `digest(secret, input.trim().to_lowercase()) == claims.digest`,返回 `Ok(true/false)`。业务层据此给「已过期 / 验证码错误」中文提示。
- 依赖:复用 workspace 已有的 `sha2 = "0.10"`(oa-integ 在用,已过 cargo audit),**仍零新增外部 crate**。
- **安全隔离(天然成立)**:`CaptchaClaims` 含 `digest` 而无 `uid/typ/jti/tv`;captcha 与 access/refresh token 因结构不同无法互相冒充。
- **过期**:120 秒,token 自带 `exp`,零服务端存储。
- **过期**:120 秒,由 token 自带 `exp` 控制,零服务端存储。

#### 3.1.3 新增接口 `GET /api/v1/auth/captcha`(公开)

- Handler 不提取 `AuthUser` → 天然公开(登录前可调)。挂载到 `login_router`(`handler.rs:9-11`),与 `/login` **共享同一限流层**(tower-governor),防刷。
- `AuthService::issue_captcha() -> AppResult<CaptchaResponse>`:
  - 读 `sys.login.captcha` 开关(辅助函数查 `sys_config`,值 `"1"` 为开)。
  - 关:返回 `{ enabled: false }`。
  - 开:`captcha::generate()` → `jwt.sign_captcha(code)` → 组装。
- 响应体(camelCase):

```jsonc
// 开关关
{ "enabled": false }
// 开关开
{
  "enabled": true,
  "token": "eyJ...",                              // 无状态 captcha token
  "svg":   "<svg ...>...</svg>"                 // 原始 SVG 字符串，前端包 data URI
}
```

- 后端返回**原始 `svg` 字符串**;前端 `'data:image/svg+xml;base64,' + btoa(svg)` 组 data URI 用 `<img>` 加载(workspace 无 base64 crate,故编码置于前端;SVG 全 ASCII,btoa 直接可用)。`<img>` 加载天然隔离 SVG 脚本(与品牌图端点防 SVG XSS 一脉相承)。

#### 3.1.4 登录校验改造 `service.rs`

- `LoginRequest` 增加两个**可选**字段:

```rust
pub captcha: Option<String>,       // 用户输入
pub captcha_token: Option<String>, // 由 /auth/captcha 下发(serde rename → captchaToken)
```

- `login()` 在**校验用户名/密码之前**插入验证码闸门:
  1. 读 `sys.login.captcha`,关 → 跳过。
  2. 开:`captcha_token`/`captcha` 任一缺失或空 → 业务错误「请输入验证码」。
  3. `jwt.verify_captcha(token, input)` → 过期/不符按 §3.1.2 返回对应业务错误。
- 错误统一走 `AppError::Business`(HTTP 200 + 业务码,前端 ElMessage 提示),与项目错误约定一致。
- 放在密码校验之前,避免无验证码时被用于暴力撞密码。

### 3.2 前端:登录页(`oa-web`)

- `api/auth.ts`:
  - 新增 `getCaptcha()` → `GET /auth/captcha`,返回 `{ enabled, token?, svg? }`。
  - `login()` 签名增加可选 `captcha?`、`captchaToken?`,透传后端。
- `pages/login/index.vue`:
  - `onMounted` 调 `getCaptcha()`:`enabled` 为真才渲染验证码框 + 图。
  - 验证码区:`<img :src="img">` + 「换一张」按钮/点击图片刷新(重新调 `getCaptcha()` 换新 `img`+`token`)。
  - 提交:启用时前端先校验验证码非空,再带 `captcha`/`captchaToken`。
  - **登录失败自动刷新验证码**(尤其验证码错/过期),避免拿旧 token 重试。
  - **接口异常处理**:`getCaptcha()` 失败时显示「验证码加载失败,点击重试」而非静默当未启用——否则开关开着但前端无框可填会与后端强制校验形成死锁。

### 3.3 密码规则前端对齐(`oa-web`)

- 新增 **`oa-web/src/composables/usePasswordPolicy.ts`**,统一封装:
  - `policy`(ref,默认值兜底)、`load()`(拉 `systemApi.getPasswordPolicy()`)。
  - `placeholder`(computed = `policy.describe`,后端人话)。
  - `validator`(Element Plus 表单校验器),内部 `checkPassword(pwd, policy)` **逐条复刻后端** `password_policy.rs:56-73`:

| 条件 | 报错文案(与后端一致) |
|---|---|
| `pwd.length < minLen` | `密码长度至少 {minLen} 位` |
| `requireUpper && !/[A-Z]/` | `密码需包含大写字母` |
| `requireLower && !/[a-z]/` | `密码需包含小写字母` |
| `requireDigit && !/[0-9]/` | `密码需包含数字` |
| `requireSpecial && !/[^A-Za-z0-9]/` | `密码需包含特殊字符` |

  > 注:后端「特殊字符」判据为 `!c.is_ascii_alphanumeric()`,前端 `/[^A-Za-z0-9]/` 与之对齐。

- `pages/org/Users.vue`:新建用户密码框(`:347`)、重置密码框(`:459`)的 placeholder 与 rules 全部改用该 composable;在打开对话框时 `load()` 拉取最新策略。
- `pages/user/Profile.vue`:**顺手统一**,改密校验从「仅长度」升级为同一 composable 的完整复杂度校验,避免三处行为不一致。
- `api/system.ts` 已有 `getPasswordPolicy()` 与 `PasswordPolicy` 类型,无需改动。

---

## 4. 数据流

**验证码登录(开关开启)**:

```
登录页 onMounted ──GET /auth/captcha──▶ issue_captcha()
                                          读 sys.login.captcha=1
                                          generate() → (code, svg)
                                          jwt.sign_captcha(code) → token
   ◀──{enabled:true, token, img}─────────
用户看图填字符 ──POST /auth/login {username,password,captcha,captchaToken}──▶
                                          login(): 读开关=1
                                          jwt.verify_captcha(token, captcha)
                                            ├─ 过期/错 → Business 错误 ─▶ 前端提示+刷新验证码
                                            └─ 通过 → 继续用户名/密码校验 → 发 token
```

**密码策略前端校验**:

```
打开「新建用户/重置密码/改密」对话框 ──GET /system/password-policy──▶ load_password_policy()
   ◀──{minLen,requireUpper,...,describe}──
   placeholder = describe;输入时 validator 逐条本地校验(失败即时标红)
   提交 ──▶ 后端 PasswordPolicy::validate 再次校验(前端为体验,后端为权威)
```

---

## 5. 错误处理

| 场景 | 后端 | 前端 |
|---|---|---|
| 开关开、未传验证码 | `Business`「请输入验证码」 | ElMessage + 刷新验证码 |
| 验证码 token 过期/验签失败 | `Business`「验证码已过期,请刷新」 | ElMessage + 刷新验证码 |
| 验证码不匹配 | `Business`「验证码错误」 | ElMessage + 刷新验证码 |
| `/auth/captcha` 请求失败 | — | 显示「加载失败,点击重试」,不静默降级 |
| 密码不合规 | `Business` + 具体规则文案 | 表单 validator 提前拦截(失败即时标红) |

---

## 6. 测试策略

- **Rust 单测(`oa-auth`)**:
  - `captcha::generate()`:长度 4、字符落在字符集、含 `<svg`。
  - `sign_captcha`/`verify_captcha`:正确(含大小写不敏感)通过、错误码拒绝、过期拒绝、篡改 token 拒绝。
- **smoke**:默认 `sys.login.captcha=0`,现有登录流程**不受影响**;新增断言:`GET /auth/captcha` 返回 200 且默认 `enabled:false`(约 2 条)。计数 `377 → 379`,同步 README 自引用断言。
- ⚠️ 「开关开 + 正确验证码登录成功」难做 smoke(答案加密在 token 内、明文不回传),改由上面 Rust 单测覆盖,避免污染登录态。

---

## 7. 涉及文件清单

**后端(`oa-server`)**

| 文件 | 改动 |
|---|---|
| `crates/oa-auth/src/captcha.rs` | 🆕 SVG 生成 + 单测 |
| `crates/oa-auth/src/lib.rs` | 导出 `captcha` 模块 |
| `crates/oa-auth/src/jwt.rs` | 加 `CaptchaClaims` + `JwtTokenProvider::sign_captcha`/`verify_captcha`(复用 enc/dec key) |
| `crates/oa-auth/src/service.rs` | `LoginRequest` 加字段;`issue_captcha()`;`login()` 验证码闸门;读开关辅助 |
| `crates/oa-auth/src/handler.rs` | `GET /captcha` route + handler(挂 `login_router` 限流) |

**前端(`oa-web`)**

| 文件 | 改动 |
|---|---|
| `src/api/auth.ts` | `getCaptcha()`;`login()` 增参 |
| `src/pages/login/index.vue` | 验证码 UI + 加载/刷新/失败处理 |
| `src/composables/usePasswordPolicy.ts` | 🆕 密码策略统一封装 |
| `src/pages/org/Users.vue` | 两处密码框对齐动态策略 |
| `src/pages/user/Profile.vue` | 升级为完整复杂度校验 |

**其它**

| 文件 | 改动 |
|---|---|
| smoke(`scripts/oa-dev.sh` 内) | 新增 captcha 接口断言 |
| `README.md` | 同步 smoke 计数 |
| `docs/openapi.yaml` | 补 `GET /auth/captcha` 契约(可选,代码即文档) |

---

## 8. 风险与权衡

- **非严格一次性**:无状态 token 在 120s 内理论可重放。缓解:短过期 + 前端每次刷新换新 token + 登录成功后用户已进入系统。对内部 OA 可接受;若日后需强一次性,可加轻量已用 nonce 缓存(届时再评估)。
- **SVG 防机器识别中等**:可被高级 OCR 破解。对内部 OA 足够;接口契约(`{enabled,token,img}`)稳定,日后若需更强可平滑替换为 PNG 方案,前端不动。
- **复用 JWT secret**:以 `sub="captcha"` 与业务 token 隔离用途,captcha token 不含身份字段,无法越权当 access token。
- **默认关闭**:`sys.login.captcha` 默认 `0`,上线不影响现有登录与 smoke;由管理员在系统设置按需开启。
- **死锁防护**:开关开但 `/auth/captcha` 偶发失败时,前端提示重试而非静默降级(见 §3.2),避免「后端要验证码、前端无框可填」的死锁。
