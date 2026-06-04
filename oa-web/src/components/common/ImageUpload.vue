<script setup lang="ts">
import { computed } from 'vue'
import { ElMessage } from 'element-plus'
import { Plus } from '@element-plus/icons-vue'
import { fileApi } from '@/api/file'

// 单张图片上传 + 预览 + 清除（系统设置 / 初始化向导共用）。
// 上传走通用 /files（bizType=branding，需 file.upload）；存公开 URL /api/v1/files/branding/{id}，
// 由后端公开端点内联返回，登录页（无 token）也能直接 <img> 显示。
const props = withDefaults(
  defineProps<{
    modelValue: string
    shape?: 'square' | 'wide'
    maxKb?: number
  }>(),
  { shape: 'square', maxKb: 1024 },
)
const emit = defineEmits<{ (e: 'update:modelValue', v: string): void }>()

const hasImg = computed(() => !!props.modelValue)

async function customUpload(opt: any) {
  const file: File = opt.file
  if (!file.type.startsWith('image/')) {
    ElMessage.error('请选择图片文件')
    return
  }
  if (file.size > props.maxKb * 1024) {
    ElMessage.error(`图片不能超过 ${props.maxKb} KB，请压缩后再传`)
    return
  }
  try {
    const res = await fileApi.upload(file, 'branding')
    emit('update:modelValue', `/api/v1/files/branding/${res.id}`)
    ElMessage.success('上传成功')
    opt.onSuccess?.(res)
  } catch (e: any) {
    opt.onError?.(e)
  }
}

function clear() {
  emit('update:modelValue', '')
}
</script>

<template>
  <div
    class="image-upload"
    :class="shape"
  >
    <div
      class="preview"
      :class="{ empty: !hasImg }"
    >
      <img
        v-if="hasImg"
        :src="modelValue"
        alt="预览"
      >
      <span
        v-else
        class="ph"
      >未设置</span>
    </div>
    <div class="ops">
      <el-upload
        :http-request="customUpload"
        :show-file-list="false"
        accept="image/*"
      >
        <el-button
          size="small"
          :icon="Plus"
        >
          {{ hasImg ? '更换图片' : '上传图片' }}
        </el-button>
      </el-upload>
      <el-button
        v-if="hasImg"
        size="small"
        text
        type="danger"
        @click="clear"
      >
        清除
      </el-button>
    </div>
  </div>
</template>

<style scoped lang="scss">
.image-upload { display: flex; align-items: center; gap: 12px; }
.preview {
  border: 1px solid var(--el-border-color, #dcdfe6);
  border-radius: 8px; overflow: hidden;
  display: grid; place-items: center;
  background: var(--el-fill-color-light, #fafbfc); flex: none;
  img { width: 100%; height: 100%; object-fit: cover; display: block; }
  .ph { color: #b6bcc4; font-size: 12px; }
}
.image-upload.square .preview { width: 64px; height: 64px; }
.image-upload.wide .preview { width: 160px; height: 64px; }
.ops { display: flex; flex-direction: column; gap: 6px; align-items: flex-start; }
</style>
