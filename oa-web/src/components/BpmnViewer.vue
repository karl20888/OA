<template>
  <div class="bpmn-wrapper">
    <div class="bpmn-canvas">
      <svg
        v-if="model"
        :viewBox="model.viewBox"
        preserveAspectRatio="xMidYMid meet"
        class="bpmn-svg"
      >
        <defs>
          <marker
            id="oa-arrow"
            viewBox="0 0 10 10"
            refX="9"
            refY="5"
            markerWidth="7"
            markerHeight="7"
            orient="auto-start-reverse"
          >
            <path
              d="M0,0 L10,5 L0,10 z"
              fill="#64748b"
            />
          </marker>
        </defs>

        <!-- 连线（先画，置于节点下层） -->
        <g
          v-for="e in model.edges"
          :key="e.id"
          class="edge"
        >
          <polyline
            :points="e.points"
            fill="none"
            stroke="#94a3b8"
            stroke-width="1.6"
            marker-end="url(#oa-arrow)"
          />
          <text
            v-if="e.label"
            :x="e.lx"
            :y="e.ly"
            class="edge-label"
          >{{ e.label }}</text>
        </g>

        <!-- 节点 -->
        <g
          v-for="n in model.nodes"
          :key="n.id"
          :class="['node', n.hl]"
        >
          <rect
            v-if="n.kind === 'task'"
            :x="n.x"
            :y="n.y"
            :width="n.w"
            :height="n.h"
            rx="8"
          />
          <polygon
            v-else-if="n.kind === 'gateway'"
            :points="n.diamond"
          />
          <template v-else>
            <circle
              :cx="n.cx"
              :cy="n.cy"
              :r="n.r"
              :class="{ end: n.type === 'endEvent' }"
            />
            <circle
              v-if="n.type === 'boundaryEvent'"
              :cx="n.cx"
              :cy="n.cy"
              :r="n.r - 3"
              class="inner"
            />
          </template>
          <text
            v-for="(ln, i) in n.label"
            :key="i"
            :x="ln.x"
            :y="ln.y"
            class="node-label"
            :class="n.kind"
          >{{ ln.t }}</text>
        </g>
      </svg>
      <div
        v-else
        class="bpmn-empty"
      >
        暂无流程图预览
      </div>
    </div>

    <div class="bpmn-legend">
      <span class="lg lg-active" />当前节点
      <span class="lg lg-done" />已完成
      <span class="lg lg-pending" />未到达
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps<{
  xml: string
  activeNodeKeys?: string[]
  finishedNodeKeys?: string[]
}>()

const EVENT_TAGS = new Set(['startEvent', 'endEvent', 'boundaryEvent',
  'intermediateCatchEvent', 'intermediateThrowEvent'])
const GATEWAY_TAGS = new Set(['exclusiveGateway', 'parallelGateway', 'inclusiveGateway',
  'eventBasedGateway', 'complexGateway'])
const TASK_TAGS = new Set(['userTask', 'serviceTask', 'scriptTask', 'manualTask', 'receiveTask',
  'sendTask', 'businessRuleTask', 'task', 'callActivity', 'subProcess'])
const NODE_TAGS = new Set([...EVENT_TAGS, ...GATEWAY_TAGS, ...TASK_TAGS])
const LINE_H = 15

const num = (v: string | null) => Number(v ?? 0)

// 把名称按列宽折成多行（中文按字宽估算），最后一行超长加省略号
function wrapText(name: string, perLine: number, maxLines: number): string[] {
  const out: string[] = []
  let s = name
  while (s.length && out.length < maxLines) {
    out.push(s.slice(0, perLine))
    s = s.slice(perLine)
  }
  if (s.length && out.length) out[out.length - 1] = out[out.length - 1].slice(0, perLine - 1) + '…'
  return out
}

const model = computed(() => {
  const xml = props.xml
  if (!xml) return null
  let doc: Document
  try {
    doc = new DOMParser().parseFromString(xml, 'application/xml')
  } catch {
    return null
  }
  if (doc.getElementsByTagName('parsererror').length) return null

  const types: Record<string, string> = {}
  const names: Record<string, string> = {}
  const bounds: Record<string, { x: number; y: number; w: number; h: number }> = {}
  const flowNames: Record<string, string> = {}
  const rawEdges: { id: string; pts: [number, number][] }[] = []

  for (const el of Array.from(doc.getElementsByTagName('*'))) {
    const ln = el.localName
    if (NODE_TAGS.has(ln)) {
      const id = el.getAttribute('id')
      if (id && !types[id]) { types[id] = ln; names[id] = el.getAttribute('name') || '' }
    } else if (ln === 'sequenceFlow') {
      const id = el.getAttribute('id')
      if (id) flowNames[id] = el.getAttribute('name') || ''
    } else if (ln === 'BPMNShape') {
      const be = el.getAttribute('bpmnElement')
      const b = Array.from(el.children).find((c) => c.localName === 'Bounds')
      if (be && b) bounds[be] = { x: num(b.getAttribute('x')), y: num(b.getAttribute('y')), w: num(b.getAttribute('width')), h: num(b.getAttribute('height')) }
    } else if (ln === 'BPMNEdge') {
      const be = el.getAttribute('bpmnElement')
      const pts = Array.from(el.children)
        .filter((c) => c.localName === 'waypoint')
        .map((w) => [num(w.getAttribute('x')), num(w.getAttribute('y'))] as [number, number])
      if (be && pts.length >= 2) rawEdges.push({ id: be, pts })
    }
  }

  const active = new Set((props.activeNodeKeys || []).filter(Boolean))
  const finished = new Set((props.finishedNodeKeys || []).filter(Boolean))

  const nodes = Object.keys(bounds).filter((id) => types[id]).map((id) => {
    const b = bounds[id]
    const t = types[id]
    const kind = EVENT_TAGS.has(t) ? 'event' : GATEWAY_TAGS.has(t) ? 'gateway' : 'task'
    const cx = b.x + b.w / 2
    const cy = b.y + b.h / 2
    const isTask = kind === 'task'
    const perLine = isTask ? Math.max(4, Math.floor((b.w - 14) / 13)) : 8
    const lines = wrapText(names[id] || id, perLine, isTask ? 3 : 2)
    // task 标签盒内居中，event/gateway 标签置于形状下方
    const baseY = isTask ? cy - ((lines.length - 1) * LINE_H) / 2 : b.y + b.h + 13
    const label = lines.map((t, i) => ({ t, x: cx, y: baseY + i * LINE_H }))
    return {
      id, type: t, kind, hl: active.has(id) ? 'active' : finished.has(id) ? 'done' : '',
      x: b.x, y: b.y, w: b.w, h: b.h, cx, cy, r: Math.min(b.w, b.h) / 2,
      diamond: `${cx},${b.y} ${b.x + b.w},${cy} ${cx},${b.y + b.h} ${b.x},${cy}`,
      label,
    }
  })

  const edges = rawEdges.map((e) => {
    const a = e.pts[0]
    const z = e.pts[e.pts.length - 1]
    const mid = e.pts.length === 2 ? [(a[0] + z[0]) / 2, (a[1] + z[1]) / 2] : e.pts[Math.floor(e.pts.length / 2)]
    return { id: e.id, points: e.pts.map((p) => p.join(',')).join(' '), label: flowNames[e.id] || '', lx: mid[0], ly: mid[1] - 4 }
  })

  if (!nodes.length) return null
  let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity
  for (const n of nodes) { minX = Math.min(minX, n.x); minY = Math.min(minY, n.y); maxX = Math.max(maxX, n.x + n.w); maxY = Math.max(maxY, n.y + n.h) }
  for (const e of rawEdges) for (const [x, y] of e.pts) { minX = Math.min(minX, x); minY = Math.min(minY, y); maxX = Math.max(maxX, x); maxY = Math.max(maxY, y) }
  const pad = 44
  // 给 event/gateway 下方标签留出额外底部空间
  const viewBox = `${minX - pad} ${minY - pad} ${maxX - minX + pad * 2} ${maxY - minY + pad * 2 + 20}`
  return { nodes, edges, viewBox }
})
</script>

<style scoped lang="scss">
.bpmn-wrapper { position: relative; }
.bpmn-canvas {
  width: 100%;
  height: 380px;
  border: 1px solid #e5e7eb;
  border-radius: 8px;
  background: #fafafa;
  overflow: hidden;
  display: flex;
  align-items: center;
  justify-content: center;
}
.bpmn-svg { width: 100%; height: 100%; }
.bpmn-empty { color: #94a3b8; font-size: 13px; }

.edge-label { fill: #64748b; font-size: 11px; text-anchor: middle; }

.node {
  rect, circle, polygon { fill: #fff; stroke: #94a3b8; stroke-width: 1.6; }
  circle.end { stroke-width: 2.8; }
  circle.inner { fill: none; stroke-width: 1.3; }
}
.node.active {
  rect, circle, polygon { fill: #fef3c7; stroke: #f59e0b; stroke-width: 2.4; }
  circle.inner { fill: none; }
}
.node.done {
  rect, circle, polygon { fill: #d1fae5; stroke: #10b981; stroke-width: 2; }
  circle.inner { fill: none; }
}
.node-label {
  fill: #1e293b; font-size: 12px; text-anchor: middle; dominant-baseline: central;
  &.event, &.gateway { fill: #475569; font-size: 11px; }
}
</style>
