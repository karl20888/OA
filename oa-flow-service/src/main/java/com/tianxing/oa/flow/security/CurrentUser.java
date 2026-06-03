package com.tianxing.oa.flow.security;

/**
 * 当前请求的用户上下文（从 Rust 主体签发的 JWT 中解出）。
 * 通过 ThreadLocal 在请求生命周期内可见。
 */
public class CurrentUser {

    private static final ThreadLocal<UserContext> CTX = new ThreadLocal<>();

    public static void set(UserContext u) { CTX.set(u); }
    public static void clear()             { CTX.remove(); }

    /** 当前用户上下文；未鉴权返回 anonymous。 */
    public static UserContext get() {
        UserContext u = CTX.get();
        return u != null ? u : UserContext.anonymous();
    }

    public static class UserContext {
        private final Long userId;
        private final String username;

        public UserContext(Long userId, String username) {
            this.userId   = userId;
            this.username = username;
        }

        public static UserContext anonymous() {
            return new UserContext(null, "anonymous");
        }

        public Long   getUserId()    { return userId; }
        public String getUsername()  { return username; }
        public boolean isAnonymous() { return userId == null; }
    }
}
