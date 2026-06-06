<template>
  <div class="ann-page">
    <header class="page-header">
      <h2 class="page-title">
        公告中心
      </h2>
      <p class="page-subtitle">
        企业公告 · 部门通知 · 制度文件
      </p>
    </header>

    <div class="layout">
      <main class="ann-main">
        <div class="oa-card filter">
          <el-radio-group
            v-model="cat"
            size="default"
          >
            <el-radio-button value="all">
              全部
            </el-radio-button>
            <el-radio-button value="group">
              集团
            </el-radio-button>
            <el-radio-button value="hr">
              人事
            </el-radio-button>
            <el-radio-button value="fin">
              财务
            </el-radio-button>
            <el-radio-button value="adm">
              行政
            </el-radio-button>
            <el-radio-button value="biz">
              业务
            </el-radio-button>
          </el-radio-group>
          <div class="filter-right">
            <el-input
              v-model="kw"
              placeholder="搜索标题"
              clearable
              :prefix-icon="Search"
              style="width: 240px"
              @keyup.enter="load"
              @clear="load"
            />
            <el-button
              v-if="canEdit"
              type="primary"
              :icon="Plus"
              @click="openCreate"
            >
              发布公告
            </el-button>
          </div>
        </div>

        <div
          v-loading="loading"
          class="ann-list"
        >
          <div
            v-for="a in list"
            :key="a.id"
            class="ann-item oa-card"
            @click="openDetail(a)"
          >
            <div class="ai-head">
              <el-tag
                :type="catTagType(a.category)"
                effect="dark"
              >
                {{ catLabel(a.category) }}
              </el-tag>
              <span class="ai-title">{{ a.title }}</span>
              <el-tag
                v-if="a.pinned"
                type="danger"
                effect="plain"
                size="small"
              >
                置顶
              </el-tag>
            </div>
            <div class="ai-summary">
              {{ summaryOf(a) }}
            </div>
            <div class="ai-meta">
              <span><el-icon><User /></el-icon> {{ a.authorName || '系统' }}</span>
              <span><el-icon><Clock /></el-icon> {{ timeOf(a) }}</span>
              <span><el-icon><View /></el-icon> {{ a.viewCount }} 浏览</span>
              <span><el-icon><Pointer /></el-icon> {{ a.likeCount }} 赞</span>
              <span><el-icon><ChatDotRound /></el-icon> {{ a.commentCount }} 评论</span>
            </div>
          </div>
          <el-empty
            v-if="!loading && list.length === 0"
            description="暂无公告"
          />
        </div>
      </main>

      <aside class="ann-side">
        <div class="oa-card">
          <div class="oa-card-header">
            <div class="title">
              置顶
            </div>
          </div>
          <ul class="side-list">
            <li
              v-for="a in topList"
              :key="a.id"
              @click="openDetail(a)"
            >
              <span
                class="dot"
                :style="{ background: catColor(a.category) }"
              />
              <span class="sl-title">{{ a.title }}</span>
            </li>
            <li
              v-if="topList.length === 0"
              class="muted-empty"
            >
              暂无置顶
            </li>
          </ul>
        </div>
        <div class="oa-card">
          <div class="oa-card-header">
            <div class="title">
              本月热门
            </div>
          </div>
          <ul class="side-list">
            <li
              v-for="(a, i) in hot"
              :key="a.id"
              @click="openDetail(a)"
            >
              <span
                class="rank"
                :class="{ top3: i < 3 }"
              >{{ i + 1 }}</span>
              <span class="sl-title">{{ a.title }}</span>
              <span class="muted">{{ a.viewCount }}</span>
            </li>
            <li
              v-if="hot.length === 0"
              class="muted-empty"
            >
              暂无数据
            </li>
          </ul>
        </div>
      </aside>
    </div>

    <!-- 详情抽屉 -->
    <el-drawer
      v-model="detailVisible"
      :title="detail?.title || '公告详情'"
      size="560px"
      direction="rtl"
    >
      <div
        v-if="detail"
        v-loading="detailLoading"
        class="ann-detail"
      >
        <div class="dt-head">
          <el-tag
            :type="catTagType(detail.category)"
            effect="dark"
            size="small"
          >
            {{ catLabel(detail.category) }}
          </el-tag>
          <el-tag
            v-if="detail.pinned"
            type="danger"
            effect="plain"
            size="small"
          >
            置顶
          </el-tag>
        </div>
        <div class="dt-meta">
          <span><el-icon><User /></el-icon> {{ detail.authorName || '系统' }}</span>
          <span><el-icon><Clock /></el-icon> {{ timeOf(detail) }}</span>
          <span><el-icon><View /></el-icon> {{ detail.viewCount }} 浏览</span>
        </div>
        <div class="dt-content">
          {{ detail.content || '（无正文）' }}
        </div>

        <div class="dt-actions">
          <el-button
            :type="detail.myLiked ? 'primary' : 'default'"
            :icon="Pointer"
            round
            :loading="liking"
            @click="toggleLike"
          >
            {{ detail.myLiked ? '已赞' : '点赞' }} · {{ detail.likeCount }}
          </el-button>
          <el-button
            v-if="canEdit"
            type="danger"
            text
            :icon="Delete"
            @click="removeAnn"
          >
            删除
          </el-button>
        </div>

        <el-divider>评论 {{ comments.length }}</el-divider>

        <div class="dt-comment-box">
          <el-input
            v-model="commentText"
            type="textarea"
            :rows="2"
            placeholder="说点什么…"
            maxlength="500"
            show-word-limit
          />
          <el-button
            type="primary"
            :loading="commenting"
            :disabled="!commentText.trim()"
            @click="submitComment"
          >
            发表评论
          </el-button>
        </div>

        <ul class="comment-list">
          <li
            v-for="c in comments"
            :key="c.id"
          >
            <div class="cm-head">
              <span class="cm-name">{{ c.userName || '匿名' }}</span>
              <span class="cm-time">{{ c.createdAt }}</span>
            </div>
            <div class="cm-body">
              {{ c.content }}
            </div>
          </li>
          <el-empty
            v-if="comments.length === 0"
            :image-size="60"
            description="还没有评论，来抢沙发吧"
          />
        </ul>
      </div>
    </el-drawer>

    <!-- 发布公告对话框 -->
    <el-dialog
      v-model="createVisible"
      title="发布公告"
      width="600px"
    >
      <el-form
        ref="createFormRef"
        :model="createForm"
        :rules="createRules"
        label-width="84px"
      >
        <el-form-item
          label="标题"
          prop="title"
        >
          <el-input
            v-model="createForm.title"
            placeholder="请输入公告标题"
            maxlength="120"
            show-word-limit
          />
        </el-form-item>
        <el-form-item
          label="分类"
          prop="category"
        >
          <el-select
            v-model="createForm.category"
            placeholder="请选择分类"
            style="width: 100%"
          >
            <el-option
              v-for="c in catOptions"
              :key="c.value"
              :label="c.label"
              :value="c.value"
            />
          </el-select>
        </el-form-item>
        <el-form-item
          label="正文"
          prop="content"
        >
          <el-input
            v-model="createForm.content"
            type="textarea"
            :rows="6"
            placeholder="请输入公告正文"
          />
        </el-form-item>
        <el-form-item label="可见范围">
          <el-radio-group v-model="createForm.visibleScope">
            <el-radio value="all">
              全体
            </el-radio>
            <el-radio value="dept">
              本部门
            </el-radio>
          </el-radio-group>
        </el-form-item>
        <el-form-item label="置顶">
          <el-switch v-model="createForm.pinned" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="createVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="creating"
          @click="submitCreate"
        >
          发布
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted, reactive } from 'vue'
import { Search, User, Clock, View, Pointer, Plus, Delete, ChatDotRound } from '@element-plus/icons-vue'
import { ElMessage, ElMessageBox, type FormInstance, type FormRules } from 'element-plus'
import { announceApi, type AnnouncementDTO, type AnnounceCommentDTO } from '@/api/announcement'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const canEdit = computed(() => auth.hasPerm('system.config.edit'))

// 分类元数据：value 对齐后端 category 取值。
const catOptions = [
  { value: 'group', label: '集团', type: 'danger', color: '#ef4444' },
  { value: 'hr', label: '人事', type: 'warning', color: '#f59e0b' },
  { value: 'fin', label: '财务', type: 'info', color: '#3b82f6' },
  { value: 'adm', label: '行政', type: 'success', color: '#10b981' },
  { value: 'biz', label: '业务', type: 'primary', color: '#8b5cf6' },
] as const

function catMeta(c?: string | null) {
  return catOptions.find(o => o.value === c)
}
function catLabel(c?: string | null) {
  return catMeta(c)?.label ?? '通知'
}
function catTagType(c?: string | null): 'primary' | 'success' | 'warning' | 'info' | 'danger' {
  return (catMeta(c)?.type ?? 'info') as any
}
function catColor(c?: string | null) {
  return catMeta(c)?.color ?? '#94a3b8'
}

function summaryOf(a: AnnouncementDTO): string {
  const t = (a.content || '').trim().replace(/\s+/g, ' ')
  if (!t) return '（无正文）'
  return t.length > 80 ? t.slice(0, 80) + '…' : t
}
function timeOf(a: AnnouncementDTO): string {
  return a.publishAt || a.createdAt || ''
}

// ── 列表 ──
const cat = ref('all')
const kw = ref('')
const loading = ref(false)
const list = ref<AnnouncementDTO[]>([])

async function load() {
  loading.value = true
  try {
    const params: { category?: string; keyword?: string } = {}
    if (cat.value !== 'all') params.category = cat.value
    if (kw.value.trim()) params.keyword = kw.value.trim()
    list.value = (await announceApi.list(params)) ?? []
  } finally {
    loading.value = false
  }
}

watch(cat, load)

const topList = computed(() => list.value.filter(a => a.pinned))
const hot = computed(() => [...list.value].sort((a, b) => b.viewCount - a.viewCount).slice(0, 5))

// ── 详情 ──
const detailVisible = ref(false)
const detailLoading = ref(false)
const detail = ref<AnnouncementDTO | null>(null)
const comments = ref<AnnounceCommentDTO[]>([])
const commentText = ref('')
const commenting = ref(false)
const liking = ref(false)

async function openDetail(a: AnnouncementDTO) {
  detail.value = a
  detailVisible.value = true
  detailLoading.value = true
  comments.value = []
  commentText.value = ''
  try {
    // GET /:id 后端自动阅读 +1，并返回 myLiked + 最新计数。
    detail.value = await announceApi.detail(a.id)
    comments.value = (await announceApi.comments(a.id)) ?? []
    // 同步列表里这条的阅读数，避免回到列表数字不一致。
    syncListItem(detail.value)
  } finally {
    detailLoading.value = false
  }
}

function syncListItem(d: AnnouncementDTO) {
  const idx = list.value.findIndex(x => x.id === d.id)
  if (idx >= 0) {
    list.value[idx] = { ...list.value[idx], viewCount: d.viewCount, likeCount: d.likeCount, commentCount: d.commentCount }
  }
}

async function toggleLike() {
  if (!detail.value) return
  liking.value = true
  try {
    const r = await announceApi.like(detail.value.id)
    detail.value = { ...detail.value, myLiked: r.liked, likeCount: r.likeCount }
    syncListItem(detail.value)
  } finally {
    liking.value = false
  }
}

async function submitComment() {
  if (!detail.value || !commentText.value.trim()) return
  commenting.value = true
  try {
    const c = await announceApi.addComment(detail.value.id, commentText.value.trim())
    comments.value.push(c)
    commentText.value = ''
    detail.value = { ...detail.value, commentCount: detail.value.commentCount + 1 }
    syncListItem(detail.value)
  } finally {
    commenting.value = false
  }
}

async function removeAnn() {
  if (!detail.value) return
  const id = detail.value.id
  await ElMessageBox.confirm('确定删除该公告？此操作不可恢复。', '删除确认', { type: 'warning' })
  await announceApi.remove(id)
  ElMessage.success('已删除')
  detailVisible.value = false
  await load()
}

// ── 发布 ──
const createVisible = ref(false)
const creating = ref(false)
const createFormRef = ref<FormInstance>()
const createForm = reactive({
  title: '',
  content: '',
  category: 'group' as string,
  visibleScope: 'all' as string,
  pinned: false,
})
const createRules: FormRules = {
  title: [{ required: true, message: '请输入标题', trigger: 'blur' }],
  category: [{ required: true, message: '请选择分类', trigger: 'change' }],
  content: [{ required: true, message: '请输入正文', trigger: 'blur' }],
}

function openCreate() {
  createForm.title = ''
  createForm.content = ''
  createForm.category = 'group'
  createForm.visibleScope = 'all'
  createForm.pinned = false
  createVisible.value = true
}

async function submitCreate() {
  if (!createFormRef.value) return
  await createFormRef.value.validate()
  creating.value = true
  try {
    await announceApi.create({
      title: createForm.title.trim(),
      content: createForm.content,
      category: createForm.category,
      visibleScope: createForm.visibleScope,
      pinned: createForm.pinned,
    })
    ElMessage.success('发布成功')
    createVisible.value = false
    await load()
  } finally {
    creating.value = false
  }
}

onMounted(load)
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.ann-page { display: flex; flex-direction: column; gap: $sp-5; }

.layout { display: grid; grid-template-columns: 1fr 300px; gap: $sp-4; align-items: start; }

.ann-main { display: flex; flex-direction: column; gap: $sp-4; min-width: 0; }
.ann-list { display: flex; flex-direction: column; gap: $sp-4; min-height: 120px; }
.filter {
  padding: $sp-3 $sp-5;
  display: flex; justify-content: space-between; align-items: center; gap: $sp-4;
}
.filter-right { display: flex; align-items: center; gap: $sp-3; }

.ann-item {
  padding: $sp-5;
  cursor: pointer;
  &:hover { box-shadow: $shadow-md; }
}
.ai-head { display: flex; align-items: center; gap: $sp-3; margin-bottom: $sp-2; }
.ai-title { font-size: $fs-md; font-weight: 600; color: $text-primary; flex: 1; }
.ai-summary { color: $text-secondary; font-size: $fs-sm; line-height: 1.7; margin-bottom: $sp-3; }
.ai-meta {
  display: flex; gap: $sp-5;
  color: $text-tertiary; font-size: $fs-xs;
  span { display: inline-flex; align-items: center; gap: 4px; }
}

.ann-side { display: flex; flex-direction: column; gap: $sp-4; }
.side-list {
  list-style: none; padding: 0; margin: 0;
  li {
    display: flex; align-items: center; gap: $sp-3;
    padding: $sp-3 $sp-5;
    cursor: pointer; transition: background $dur-fast $ease;
    border-bottom: 1px solid $border-light;
    &:hover { background: $bg-hover; }
    &:last-child { border-bottom: none; }
    &.muted-empty { color: $text-tertiary; font-size: $fs-sm; cursor: default; &:hover { background: none; } }
    .dot { width: 8px; height: 8px; border-radius: 50%; flex-shrink: 0; }
    .sl-title {
      flex: 1; min-width: 0; font-size: $fs-sm;
      overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    }
    .muted { color: $text-tertiary; font-size: $fs-xs; }
    .rank {
      width: 20px; height: 20px;
      background: $bg-active; color: $text-tertiary;
      display: grid; place-items: center;
      border-radius: $radius-sm; font-size: $fs-xs;
      font-weight: 600;
      &.top3 { background: $gradient-primary; color: #fff; }
    }
  }
}

// ── 详情抽屉 ──
.ann-detail { display: flex; flex-direction: column; gap: $sp-4; }
.dt-head { display: flex; align-items: center; gap: $sp-2; }
.dt-meta {
  display: flex; flex-wrap: wrap; gap: $sp-4;
  color: $text-tertiary; font-size: $fs-xs;
  span { display: inline-flex; align-items: center; gap: 4px; }
}
.dt-content {
  color: $text-primary; font-size: $fs-sm; line-height: 1.8;
  white-space: pre-wrap; word-break: break-word;
}
.dt-actions { display: flex; align-items: center; gap: $sp-3; }
.dt-comment-box {
  display: flex; flex-direction: column; gap: $sp-2; align-items: flex-end;
}
.comment-list {
  list-style: none; padding: 0; margin: 0;
  display: flex; flex-direction: column; gap: $sp-3;
  li {
    padding: $sp-3;
    background: $bg-hover; border-radius: $radius-sm;
  }
  .cm-head { display: flex; justify-content: space-between; margin-bottom: 4px; }
  .cm-name { font-weight: 600; font-size: $fs-sm; color: $text-primary; }
  .cm-time { color: $text-tertiary; font-size: $fs-xs; }
  .cm-body { color: $text-secondary; font-size: $fs-sm; line-height: 1.6; word-break: break-word; }
}

@media (max-width: 1080px) {
  .layout { grid-template-columns: 1fr; }
}
</style>
