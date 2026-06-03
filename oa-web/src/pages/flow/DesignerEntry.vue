<template>
  <!-- 分发壳：默认走向导；?mode=advanced 或从已部署定义带 ?key 来 → 走高级 BPMN 画布。
       :key 绑 fullPath，切换 mode 时强制重建子组件，避免状态串扰。 -->
  <Designer
    v-if="isAdvanced"
    :key="route.fullPath"
  />
  <FlowWizard
    v-else
    :key="route.fullPath"
  />
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import FlowWizard from '@/pages/flow/FlowWizard.vue'
import Designer from '@/pages/flow/Designer.vue'

const route = useRoute()

// 高级模式判据：显式 ?mode=advanced，或从「已部署定义」编辑而来（带 ?key，无 wizardModel）。
const isAdvanced = computed(() => route.query.mode === 'advanced' || !!route.query.key)
</script>
