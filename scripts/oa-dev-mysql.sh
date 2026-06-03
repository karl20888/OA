#!/usr/bin/env bash
# 本地 MySQL 后端启动包装：固定注入 OA_DB_BACKEND / OA_MYSQL_URL 后转调 oa-dev.sh。
#
# 前提：常驻 mysql 容器 tianxing-oa-mysql 在跑（端口 13306，库 oa_main，账号 oa/oapwd，
#       数据卷 tianxing-oa-mysql-data 持久化，--restart unless-stopped 自动拉起）。
#       若容器不在，先起：
#         docker run -d --name tianxing-oa-mysql --restart unless-stopped \
#           -p 13306:3306 -v tianxing-oa-mysql-data:/var/lib/mysql \
#           -e MYSQL_ROOT_PASSWORD=rootpwd -e MYSQL_DATABASE=oa_main \
#           -e MYSQL_USER=oa -e MYSQL_PASSWORD=oapwd \
#           mysql:8.0 --default-authentication-plugin=mysql_native_password
#
# 用法（与 oa-dev.sh 完全一致，只是后端走 MySQL）：
#   ./scripts/oa-dev-mysql.sh start | stop | restart | smoke | status | logs ...
#
# 覆盖连接串：OA_MYSQL_URL=mysql://user:pwd@host:port/db ./scripts/oa-dev-mysql.sh start
export OA_DB_BACKEND=mysql
export OA_MYSQL_URL="${OA_MYSQL_URL:-mysql://oa:oapwd@127.0.0.1:13306/oa_main}"
exec "$(dirname "$0")/oa-dev.sh" "$@"
