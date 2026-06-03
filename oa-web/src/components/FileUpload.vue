<script setup lang="ts">
import { ref, watch } from 'vue'
import { ElMessage } from 'element-plus'
import { fileApi, type Attachment } from '@/api/file'

// 通用附件上传组件（item28）。复用于公文扫描件 / 培训资料 / 用印文件 / 报表等场景。
const props = defineProps<{
  bizType: string
  bizId?: string
  list?: Attachment[] // 编辑态回显已有附件
  readonly?: boolean
}>()
const emit = defineEmits<{
  (e: 'uploaded', att: Attachment): void
  (e: 'removed', id: number): void
}>()

const items = ref<Attachment[]>(props.list ? [...props.list] : [])
watch(
  () => props.list,
  (v) => {
    if (v) items.value = [...v]
  },
)

async function customUpload(opt: any) {
  try {
    const res = await fileApi.upload(opt.file, props.bizType, props.bizId)
    const att: Attachment = {
      id: res.id,
      bizType: props.bizType,
      bizId: props.bizId,
      fileName: res.fileName,
      mime: res.mime,
      size: res.size,
      storageKind: 'local',
      uploadedBy: 0,
      createdAt: '',
    }
    items.value.unshift(att)
    emit('uploaded', att)
    opt.onSuccess?.(res)
    ElMessage.success('上传成功')
  } catch (e: any) {
    opt.onError?.(e)
  }
}

async function refresh() {
  items.value = await fileApi.list(props.bizType, props.bizId)
}

async function doRemove(id: number) {
  await fileApi.remove(id)
  items.value = items.value.filter((i) => i.id !== id)
  emit('removed', id)
}

function download(att: Attachment) {
  fileApi.download(att.id, att.fileName).catch(() => ElMessage.error('下载失败'))
}

defineExpose({ refresh, items })
</script>

<template>
  <div class="file-upload">
    <el-upload
      v-if="!readonly"
      :http-request="customUpload"
      :show-file-list="false"
      multiple
    >
      <el-button
        type="primary"
        plain
        size="small"
      >
        上传附件
      </el-button>
    </el-upload>
    <ul class="att-list">
      <li
        v-for="a in items"
        :key="a.id"
      >
        <el-link
          type="primary"
          @click="download(a)"
        >
          {{ a.fileName }}
        </el-link>
        <span class="size">{{ (a.size / 1024).toFixed(1) }} KB</span>
        <el-button
          v-if="!readonly"
          link
          type="danger"
          size="small"
          @click="doRemove(a.id)"
        >
          删除
        </el-button>
      </li>
      <li
        v-if="!items.length"
        class="empty"
      >
        暂无附件
      </li>
    </ul>
  </div>
</template>

<style scoped>
.att-list {
  list-style: none;
  padding: 0;
  margin: 8px 0 0;
}
.att-list li {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 2px 0;
}
.att-list .size {
  color: #999;
  font-size: 12px;
}
.att-list .empty {
  color: #bbb;
  font-size: 12px;
}
</style>
