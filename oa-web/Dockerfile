# syntax=docker/dockerfile:1.6
# ── 前端多阶段构建：pnpm build → Nginx 提供静态 + 反代 API ──
FROM node:22-alpine AS builder
WORKDIR /build

RUN corepack enable && corepack prepare pnpm@10.28.2 --activate

COPY package.json pnpm-lock.yaml ./
RUN pnpm install --frozen-lockfile

COPY . .
RUN pnpm build

# ── Nginx 运行 ──
FROM nginx:1.25-alpine AS runtime

# 把 vite build 出的静态文件放 nginx 默认根目录
COPY --from=builder /build/dist /usr/share/nginx/html

# 反代配置：API → oa-server，SSE 走长连接
COPY nginx.conf /etc/nginx/conf.d/default.conf

EXPOSE 80

HEALTHCHECK --interval=15s --timeout=3s --retries=3 \
    CMD wget -q -O- http://127.0.0.1/ >/dev/null 2>&1 || exit 1

CMD ["nginx", "-g", "daemon off;"]
