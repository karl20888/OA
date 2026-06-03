<template>
  <div class="integ-page">
    <div class="stat-cards">
      <el-card
        v-for="c in statCards"
        :key="c.label"
        shadow="hover"
        class="stat-card"
      >
        <div class="stat-val">
          {{ c.value }}
        </div>
        <div class="stat-label">
          {{ c.label }}
        </div>
      </el-card>
    </div>

    <el-card shadow="never">
      <el-tabs
        v-model="tab"
        @tab-change="onTab"
      >
        <!-- 开放应用 -->
        <el-tab-pane
          label="开放接口应用"
          name="app"
        >
          <div class="bar">
            <el-button
              type="success"
              :icon="Plus"
              @click="createApp"
            >
              创建应用（生成 AppKey/Secret）
            </el-button>
          </div>
          <el-table
            v-loading="loading"
            :data="apps"
            stripe
          >
            <el-table-column
              prop="appKey"
              label="AppKey"
              width="280"
            />
            <el-table-column
              prop="name"
              label="名称"
              min-width="120"
            />
            <el-table-column
              prop="callCount"
              label="调用次数"
              width="90"
            />
            <el-table-column
              prop="status"
              label="状态"
              width="80"
            />
            <el-table-column
              label="操作"
              width="80"
              fixed="right"
            >
              <template #default="{ row }">
                <el-button
                  link
                  type="danger"
                  @click="delApp(row)"
                >
                  删除
                </el-button>
              </template>
            </el-table-column>
          </el-table>
        </el-tab-pane>

        <!-- Webhook -->
        <el-tab-pane
          label="Webhook 订阅"
          name="webhook"
        >
          <div class="bar">
            <el-button
              type="success"
              :icon="Plus"
              @click="openWebhook"
            >
              新增订阅
            </el-button>
          </div>
          <el-table
            v-loading="loading"
            :data="webhooks"
            stripe
          >
            <el-table-column
              prop="name"
              label="名称"
              width="140"
            />
            <el-table-column
              prop="event"
              label="订阅事件"
              width="160"
            />
            <el-table-column
              prop="url"
              label="回调 URL"
              min-width="200"
            />
            <el-table-column
              label="启用"
              width="90"
            >
              <template #default="{ row }">
                <el-switch
                  :model-value="row.enabled === 1"
                  @change="() => toggleHook(row)"
                />
              </template>
            </el-table-column>
            <el-table-column
              label="操作"
              width="80"
              fixed="right"
            >
              <template #default="{ row }">
                <el-button
                  link
                  type="danger"
                  @click="delHook(row)"
                >
                  删除
                </el-button>
              </template>
            </el-table-column>
          </el-table>
        </el-tab-pane>

        <!-- 多通道通知 -->
        <el-tab-pane
          label="多通道通知"
          name="notify"
        >
          <el-form
            :inline="true"
            class="bar"
          >
            <el-form-item label="通道">
              <el-select
                v-model="notifyForm.channel"
                style="width:120px"
              >
                <el-option
                  v-for="(label, val) in NOTIFY_CHANNEL"
                  :key="val"
                  :label="label"
                  :value="val"
                />
              </el-select>
            </el-form-item>
            <el-form-item label="接收">
              <el-input
                v-model="notifyForm.target"
                placeholder="手机/邮箱/openid"
                style="width:180px"
              />
            </el-form-item>
            <el-form-item label="内容">
              <el-input
                v-model="notifyForm.content"
                placeholder="通知内容"
                style="width:200px"
              />
            </el-form-item>
            <el-button
              type="primary"
              @click="doNotify"
            >
              发送
            </el-button>
          </el-form>
          <el-table
            v-loading="loading"
            :data="notifyLogs"
            stripe
          >
            <el-table-column
              label="通道"
              width="100"
            >
              <template #default="{ row }">
                {{ NOTIFY_CHANNEL[row.channel] || row.channel }}
              </template>
            </el-table-column>
            <el-table-column
              prop="target"
              label="接收方"
              width="180"
            />
            <el-table-column
              prop="content"
              label="内容"
              min-width="160"
            />
            <el-table-column
              prop="status"
              label="状态"
              width="80"
            />
            <el-table-column
              prop="createdAt"
              label="时间"
              width="170"
            />
          </el-table>
        </el-tab-pane>

        <!-- SSO 绑定 -->
        <el-tab-pane
          label="SSO 账号绑定"
          name="sso"
        >
          <div class="bar">
            <el-button
              type="success"
              :icon="Plus"
              @click="openBinding"
            >
              新增绑定
            </el-button>
          </div>
          <el-table
            v-loading="loading"
            :data="bindings"
            stripe
          >
            <el-table-column
              prop="provider"
              label="平台"
              width="120"
            />
            <el-table-column
              prop="externalId"
              label="第三方 ID"
              min-width="180"
            />
            <el-table-column
              prop="userName"
              label="OA 用户"
              width="120"
            />
            <el-table-column
              label="操作"
              width="80"
              fixed="right"
            >
              <template #default="{ row }">
                <el-button
                  link
                  type="danger"
                  @click="delBinding(row)"
                >
                  解绑
                </el-button>
              </template>
            </el-table-column>
          </el-table>
        </el-tab-pane>
      </el-tabs>
    </el-card>

    <el-dialog
      v-model="webhookVisible"
      title="新增 Webhook"
      width="460px"
    >
      <el-form
        :model="hookForm"
        label-width="80px"
      >
        <el-form-item
          label="名称"
          required
        >
          <el-input v-model="hookForm.name" />
        </el-form-item>
        <el-form-item
          label="事件"
          required
        >
          <el-input
            v-model="hookForm.event"
            placeholder="如 flow.approved"
          />
        </el-form-item>
        <el-form-item
          label="回调URL"
          required
        >
          <el-input v-model="hookForm.url" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="webhookVisible = false">
          取消
        </el-button><el-button
          type="primary"
          @click="saveHook"
        >
          保存
        </el-button>
      </template>
    </el-dialog>

    <el-dialog
      v-model="bindingVisible"
      title="新增 SSO 绑定"
      width="460px"
    >
      <el-form
        :model="bindForm"
        label-width="90px"
      >
        <el-form-item
          label="平台"
          required
        >
          <el-select
            v-model="bindForm.provider"
            style="width:100%"
          >
            <el-option
              label="钉钉"
              value="dingtalk"
            /><el-option
              label="企业微信"
              value="wecom"
            /><el-option
              label="飞书"
              value="feishu"
            />
          </el-select>
        </el-form-item>
        <el-form-item
          label="第三方ID"
          required
        >
          <el-input v-model="bindForm.externalId" />
        </el-form-item>
        <el-form-item
          label="OA用户ID"
          required
        >
          <el-input-number
            v-model="bindForm.userId"
            :min="1"
          />
        </el-form-item>
        <el-form-item label="用户名">
          <el-input v-model="bindForm.userName" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="bindingVisible = false">
          取消
        </el-button><el-button
          type="primary"
          @click="saveBinding"
        >
          保存
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted, computed } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Plus } from '@element-plus/icons-vue'
import { integApi, NOTIFY_CHANNEL, type IntegApp, type Webhook, type NotifyLog, type SsoBinding } from '@/api/integ'

const tab = ref('app')
const loading = ref(false)
const stats = ref<any>({})
const apps = ref<IntegApp[]>([])
const webhooks = ref<Webhook[]>([])
const notifyLogs = ref<NotifyLog[]>([])
const bindings = ref<SsoBinding[]>([])

const statCards = computed(() => [
  { label: '开放应用', value: stats.value.apps ?? 0 },
  { label: '启用 Webhook', value: stats.value.webhooks ?? 0 },
  { label: '通知流水', value: stats.value.notifies ?? 0 },
  { label: 'SSO 绑定', value: stats.value.ssoBindings ?? 0 },
])

async function refreshStats() { stats.value = await integApi.stats() }
async function loadApps() { loading.value = true; try { apps.value = await integApi.apps(); await refreshStats() } finally { loading.value = false } }
async function loadHooks() { loading.value = true; try { webhooks.value = await integApi.webhooks(); await refreshStats() } finally { loading.value = false } }
async function loadNotify() { loading.value = true; try { notifyLogs.value = await integApi.notifyLogs(); await refreshStats() } finally { loading.value = false } }
async function loadBindings() { loading.value = true; try { bindings.value = await integApi.bindings(); await refreshStats() } finally { loading.value = false } }
function onTab(name: string) { ({ app: loadApps, webhook: loadHooks, notify: loadNotify, sso: loadBindings } as any)[name]?.() }

async function createApp() {
  try {
    const { value: name } = await ElMessageBox.prompt('应用名称', '创建开放应用', { inputValue: '新对接应用' })
    const r = await integApi.createApp(name)
    ElMessageBox.alert(`AppKey: ${r.appKey}\nAppSecret: ${r.appSecret}\n\n请妥善保存，Secret 仅此一次完整展示。`, '创建成功', { type: 'success' })
    loadApps()
  } catch (e) {}
}
async function delApp(row: IntegApp) { await integApi.removeApp(row.id); ElMessage.success('已删除'); loadApps() }

const webhookVisible = ref(false)
const hookForm = reactive<any>({})
function openWebhook() { hookForm.name = ''; hookForm.event = ''; hookForm.url = ''; webhookVisible.value = true }
async function saveHook() {
  if (!hookForm.name || !hookForm.event || !hookForm.url) { ElMessage.warning('名称/事件/URL 必填'); return }
  await integApi.createWebhook(hookForm); ElMessage.success('已新增'); webhookVisible.value = false; loadHooks()
}
async function toggleHook(row: Webhook) { await integApi.toggleWebhook(row.id); loadHooks() }
async function delHook(row: Webhook) { await integApi.removeWebhook(row.id); ElMessage.success('已删除'); loadHooks() }

const notifyForm = reactive<any>({ channel: 'sms', target: '', content: '' })
async function doNotify() {
  if (!notifyForm.target) { ElMessage.warning('接收方必填'); return }
  await integApi.notify({ ...notifyForm }); ElMessage.success('已发送（mock）'); loadNotify()
}

const bindingVisible = ref(false)
const bindForm = reactive<any>({ provider: 'dingtalk', userId: 1 })
function openBinding() { bindForm.provider = 'dingtalk'; bindForm.externalId = ''; bindForm.userId = 1; bindForm.userName = ''; bindingVisible.value = true }
async function saveBinding() {
  if (!bindForm.externalId) { ElMessage.warning('第三方ID 必填'); return }
  await integApi.createBinding(bindForm); ElMessage.success('已绑定'); bindingVisible.value = false; loadBindings()
}
async function delBinding(row: SsoBinding) { await integApi.removeBinding(row.id); ElMessage.success('已解绑'); loadBindings() }

onMounted(loadApps)
</script>

<style scoped>
.integ-page { display: flex; flex-direction: column; gap: 14px; }
.stat-cards { display: grid; grid-template-columns: repeat(4, 1fr); gap: 14px; }
.stat-card { text-align: center; }
.stat-val { font-size: 26px; font-weight: 700; color: var(--el-color-primary); }
.stat-label { color: var(--el-text-color-secondary); margin-top: 4px; }
.bar { display: flex; gap: 10px; align-items: center; margin-bottom: 12px; }
</style>
