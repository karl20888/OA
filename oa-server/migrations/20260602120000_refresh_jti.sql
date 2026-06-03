-- refresh token 一次性轮换：记录每个用户「当前有效的 refresh token jti」。
-- 登录/刷新时写入新签发 refresh 的 jti；刷新时校验来访 refresh 的 jti 必须等于此值，
-- 据此实现一次性轮换 + 复用检测（旧 refresh 一经轮换其 jti 即与库内不符，被拒）。
-- 不动 token_version，故不影响 access token 与其它会话（与登出/改密的全量吊销区分开）。
ALTER TABLE sys_user ADD COLUMN refresh_jti TEXT;
