# 天行 OA · Kubernetes 部署

## 文件

| 文件 | 说明 |
|---|---|
| `namespace.yaml`           | 命名空间 tianxing-oa |
| `configmap.yaml`           | ConfigMap（跨服务 URL、JVM 参数）+ Secret（JWT secret 占位） |
| `oa-server.yaml`           | Rust 主体 Deployment（**默认 replicas:1**，因 SQLite 单写 + RWO PVC；HPA 已注释禁用，切 MySQL 后再恢复多副本，liveness=livez，readiness=readyz）+ PVC 10Gi |
| `oa-flow-service.yaml`     | Java 流程 Deployment（2 副本，HPA 2-6） |
| `oa-web.yaml`              | Vue 静态 Deployment + Ingress + TLS |

## 上线步骤

```bash
# 1. 镜像推到私有仓库（替换 tianxing/* 为实际镜像名）
docker compose build
docker tag tianxing/oa-server:dev   harbor.example.com/oa/oa-server:1.0.0
# ... 三镜像同理 ...
docker push harbor.example.com/oa/oa-server:1.0.0

# 2. 替换 yaml 中 image 引用
sed -i 's|tianxing/oa-server:dev|harbor.example.com/oa/oa-server:1.0.0|' k8s/oa-server.yaml
# ... 三服务同理 ...

# 3. 注入生产 JWT secret
JWT=$(openssl rand -base64 64 | tr -d '\n')
kubectl create secret generic oa-secret -n tianxing-oa \
  --from-literal=OA_JWT__SECRET="$JWT" \
  --from-literal=OA_JWT_SECRET="$JWT" \
  --dry-run=client -o yaml | kubectl apply -f -

# 4. 改 Ingress 域名
sed -i 's|oa.example.com|oa.yourcompany.com|' k8s/oa-web.yaml

# 5. apply
kubectl apply -f k8s/namespace.yaml
kubectl apply -f k8s/configmap.yaml
kubectl apply -f k8s/oa-server.yaml
kubectl apply -f k8s/oa-flow-service.yaml
kubectl apply -f k8s/oa-web.yaml

# 6. 验证
kubectl get pods -n tianxing-oa
kubectl logs -n tianxing-oa -l app=oa-server --tail=50
```

## 副本数与数据库后端的约束

- **默认 SQLite**：`oa-server.yaml` 锁 `replicas: 1`、HPA 整段注释禁用。原因：SQLite 是单文件单写，且数据卷用 `ReadWriteOnce` PVC（无法被多 Pod 同时挂载），多副本会调度失败/数据损坏。
- **切到 MySQL 后**：把 `oa-server.yaml` 的 `replicas` 调回 2、取消文件末尾 HPA 整段的注释（minReplicas:2 / maxReplicas:6），并删除 Deployment 的 `volumeMounts`/`volumes` 与 PVC（MySQL 为外部托管，不再需要本地卷）。HPA 还需集群装有 metrics-server。

## 切 MySQL

1. 部署 MySQL StatefulSet 或用云 RDS（推荐）
2. 改 `configmap.yaml` 的 `OA_DATABASE__URL`：`mysql://oa:pwd@mysql.tianxing-oa.svc:3306/oa_main`
3. Rust 端代码 `sqlx` feature 改 `mysql`（参考 docs/上线前清单.md §1）
4. Java 端 `application.yml` 改 MySQL JDBC
5. 迁移**随服务启动自动执行**：迁移以 `sqlx::migrate!` 宏编译期内嵌进 `oa-server` 二进制，Pod 起来即自动 migrate。二进制不解析任何命令行参数（**无 `--migrate-only` 之类开关**），无需也无法手动单跑迁移；如需"先迁移再放流量"，可用 initContainer 跑同一镜像或借助就绪探针延迟接流。
6. 按上一节恢复多副本 + HPA。
