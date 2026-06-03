# syntax=docker/dockerfile:1.6
# ── Java 流程服务多阶段构建 ──
# 阶段 1：mvn package
# 阶段 2：JRE 11 运行
FROM maven:3.9-eclipse-temurin-11 AS builder
WORKDIR /build

# 利用 maven local repo 缓存
COPY pom.xml ./
RUN mvn -B -q dependency:go-offline

COPY src ./src
RUN mvn -B -q -DskipTests package && \
    mv target/oa-flow-service.jar /tmp/app.jar

# ── 运行镜像 ──
FROM eclipse-temurin:11-jre-jammy AS runtime

RUN useradd --create-home --uid 1001 oa && \
    apt-get update && apt-get install -y --no-install-recommends curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder --chown=oa:oa /tmp/app.jar /app/app.jar
USER oa

EXPOSE 8081

# JVM 调优（容器友好）：堆用 70% 内存，G1GC
ENV JAVA_OPTS="-XX:MaxRAMPercentage=70 -XX:+UseG1GC -XX:+ExitOnOutOfMemoryError"

HEALTHCHECK --interval=15s --timeout=3s --start-period=40s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8081/api/internal/v1/flow-engine/healthz || exit 1

ENTRYPOINT ["sh", "-c", "exec java $JAVA_OPTS -jar /app/app.jar"]
