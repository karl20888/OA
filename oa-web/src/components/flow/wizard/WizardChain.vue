<template>
  <div class="wizard-chain">
    <!-- 发起人（只读固定头） -->
    <div class="chain-endpoint start">
      <el-icon :size="18">
        <Promotion />
      </el-icon>
      <div class="ep-text">
        <div class="ep-title">
          发起人
        </div>
        <div class="ep-sub">
          {{ starterName }}
        </div>
      </div>
    </div>

    <!-- 发起人 → 首节点 之间的插入点 -->
    <div class="connector">
      <span class="line" />
      <el-button
        class="add-btn"
        :icon="Plus"
        circle
        size="small"
        @click="emit('add', 0)"
      />
    </div>

    <!-- 节点链 -->
    <template
      v-for="(n, i) in nodes"
      :key="n.id"
    >
      <WizardNodeCard
        :node="n"
        :index="i"
        :field-label-map="fieldLabelMap"
        :role-name-map="roleNameMap"
        @edit="emit('edit', i)"
        @remove="emit('remove', i)"
      />
      <div class="connector">
        <span class="line" />
        <el-button
          class="add-btn"
          :icon="Plus"
          circle
          size="small"
          @click="emit('add', i + 1)"
        />
      </div>
    </template>

    <!-- 结束（只读固定尾） -->
    <div class="chain-endpoint end">
      <el-icon :size="18">
        <CircleCheck />
      </el-icon>
      <div class="ep-text">
        <div class="ep-title">
          结束
        </div>
        <div class="ep-sub">
          审批通过后办结
        </div>
      </div>
    </div>

    <el-empty
      v-if="!nodes.length"
      description="还没有审批节点，点上面的「+」添加第一个节点"
      :image-size="80"
      class="chain-empty"
    />
  </div>
</template>

<script setup lang="ts">
import { Promotion, CircleCheck, Plus } from '@element-plus/icons-vue'
import type { WizardNode } from '@/types/flowWizard'
import { useAuthStore } from '@/stores/auth'
import WizardNodeCard from './WizardNodeCard.vue'

defineProps<{
  nodes: WizardNode[]
  fieldLabelMap: Record<string, string>
  roleNameMap?: Record<string, string>
}>()

const emit = defineEmits<{
  (e: 'add', insertAt: number): void
  (e: 'edit', index: number): void
  (e: 'remove', index: number): void
}>()

const auth = useAuthStore()
const starterName = auth.user?.nickname || auth.user?.username || '当前用户'
</script>

<style scoped lang="scss">
@use '@/styles/variables.scss' as *;

.wizard-chain {
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: $sp-4 0;
}

.chain-endpoint {
  display: flex;
  align-items: center;
  gap: $sp-3;
  width: 420px;
  max-width: 100%;
  padding: $sp-3 $sp-5;
  border-radius: $radius-lg;
  color: $text-inverse;
  &.start { background: $brand-primary; }
  &.end { background: $text-secondary; }
}
.ep-text { display: flex; flex-direction: column; }
.ep-title { font-weight: 600; font-size: $fs-base; }
.ep-sub { font-size: $fs-xs; opacity: 0.85; }

.connector {
  position: relative;
  height: 44px;
  display: flex;
  justify-content: center;
  align-items: center;
  .line {
    position: absolute;
    top: 0; bottom: 0;
    width: 2px;
    background: $border-strong;
  }
  .add-btn {
    position: relative;
    z-index: 1;
    background: $bg-card;
  }
}

.chain-empty { margin-top: $sp-2; }
</style>
