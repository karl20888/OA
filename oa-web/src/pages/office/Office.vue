<template>
  <div class="office-page">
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
        <!-- 会议预约 -->
        <el-tab-pane
          label="会议预约"
          name="meeting"
        >
          <div class="bar">
            <el-button
              type="success"
              :icon="Plus"
              @click="openMeeting"
            >
              预约会议
            </el-button>
            <span class="muted">同会议室时间段重叠会被冲突检测拦截</span>
          </div>
          <el-table
            v-loading="loading"
            :data="meetings"
            stripe
          >
            <el-table-column
              prop="title"
              label="会议主题"
              min-width="160"
            />
            <el-table-column
              prop="roomName"
              label="会议室"
              width="120"
            />
            <el-table-column
              prop="startTime"
              label="开始"
              width="150"
            />
            <el-table-column
              prop="endTime"
              label="结束"
              width="150"
            />
            <el-table-column
              prop="organizerName"
              label="组织者"
              width="100"
            />
            <el-table-column
              label="状态"
              width="90"
            >
              <template #default="{ row }">
                <el-tag :type="row.status === 'booked' ? 'success' : 'info'">
                  {{ row.status === 'booked' ? '已预约' : row.status === 'cancelled' ? '已取消' : '已结束' }}
                </el-tag>
              </template>
            </el-table-column>
            <el-table-column
              label="操作"
              width="90"
              fixed="right"
            >
              <template #default="{ row }">
                <el-button
                  v-if="row.status === 'booked'"
                  link
                  type="danger"
                  @click="cancelM(row)"
                >
                  取消
                </el-button>
              </template>
            </el-table-column>
          </el-table>
        </el-tab-pane>

        <!-- 办公用品 -->
        <el-tab-pane
          label="办公用品"
          name="supply"
        >
          <el-alert
            v-if="low.length"
            type="warning"
            :closable="false"
            show-icon
            class="bar"
            :title="`低库存预警：${low.map(s => s.name).join('、')}`"
          />
          <div class="bar">
            <el-button
              type="success"
              :icon="Plus"
              @click="openSupply"
            >
              新增用品
            </el-button>
          </div>
          <el-table
            v-loading="loading"
            :data="supplies"
            stripe
          >
            <el-table-column
              prop="sku"
              label="物料编号"
              width="120"
            />
            <el-table-column
              prop="name"
              label="名称"
              min-width="140"
            />
            <el-table-column
              prop="category"
              label="类别"
              width="90"
            />
            <el-table-column
              label="库存"
              width="110"
            >
              <template #default="{ row }">
                <el-tag :type="row.stock <= row.lowThreshold ? 'danger' : 'success'">
                  {{ row.stock }} {{ row.unit }}
                </el-tag>
              </template>
            </el-table-column>
            <el-table-column
              prop="lowThreshold"
              label="预警阈值"
              width="90"
            />
            <el-table-column
              label="操作"
              width="90"
              fixed="right"
            >
              <template #default="{ row }">
                <el-button
                  link
                  type="primary"
                  @click="openClaim(row)"
                >
                  申领
                </el-button>
              </template>
            </el-table-column>
          </el-table>
        </el-tab-pane>

        <!-- 印章管理（item15）-->
        <el-tab-pane
          label="印章管理"
          name="seal"
        >
          <!-- 待用印登记（P3-E2 / item8）：已批准用印申请 → 登记到印章 → 用印记录可溯源 -->
          <div
            v-if="sealPending.length"
            class="dispatch-box"
          >
            <div class="dispatch-head">
              🔖 待用印登记 {{ sealPending.length }} 单（用印申请已批准，请登记到印章）
            </div>
            <el-table
              :data="sealPending"
              size="small"
              stripe
            >
              <el-table-column
                prop="applicantUsername"
                label="申请人"
                width="110"
              />
              <el-table-column
                prop="sealType"
                label="用印类型"
                width="110"
              />
              <el-table-column
                prop="fileName"
                label="用印文件"
                min-width="130"
                show-overflow-tooltip
              />
              <el-table-column
                prop="copies"
                label="份数"
                width="70"
              />
              <el-table-column
                prop="reason"
                label="事由"
                min-width="120"
                show-overflow-tooltip
              />
              <el-table-column
                label="操作"
                width="90"
                fixed="right"
              >
                <template #default="{ row }">
                  <el-button
                    link
                    type="primary"
                    @click="openRegisterUse(row)"
                  >
                    登记
                  </el-button>
                </template>
              </el-table-column>
            </el-table>
          </div>
          <div class="bar">
            <el-button
              type="success"
              :icon="Plus"
              @click="openSeal"
            >
              新增印章
            </el-button>
            <span class="muted">登记台账 → 借用/归还 → 用印记录溯源</span>
          </div>
          <el-table
            v-loading="loading"
            :data="seals"
            stripe
          >
            <el-table-column
              prop="name"
              label="印章名称"
              min-width="140"
            />
            <el-table-column
              prop="sealType"
              label="类型"
              width="110"
            />
            <el-table-column
              prop="keeperName"
              label="保管人"
              width="110"
            />
            <el-table-column
              label="状态"
              width="90"
            >
              <template #default="{ row }">
                <el-tag :type="row.status === 'normal' ? 'success' : 'warning'">
                  {{ row.status === 'normal' ? '在库' : '借出' }}
                </el-tag>
              </template>
            </el-table-column>
            <el-table-column
              label="操作"
              width="200"
              fixed="right"
            >
              <template #default="{ row }">
                <el-button
                  v-if="row.status === 'normal'"
                  link
                  type="primary"
                  @click="openBorrow(row)"
                >
                  借用
                </el-button>
                <el-button
                  v-else
                  link
                  type="warning"
                  @click="returnS(row)"
                >
                  归还
                </el-button>
                <el-button
                  link
                  @click="openSealRec(row)"
                >
                  记录
                </el-button>
              </template>
            </el-table-column>
          </el-table>
        </el-tab-pane>

        <!-- 车辆管理（item16）-->
        <el-tab-pane
          label="车辆管理"
          name="vehicle"
        >
          <el-alert
            v-if="vAlert.length"
            type="warning"
            :closable="false"
            show-icon
            class="bar"
            :title="`保养/年检将到期：${vAlert.join('、')}`"
          />
          <!-- 待派车（P3-D / item9）：已批准用车申请 → 指派车辆+司机 → 生成行车记录 -->
          <div
            v-if="pending.length"
            class="dispatch-box"
          >
            <div class="dispatch-head">
              🚐 待派车 {{ pending.length }} 单（用车申请已批准，请指派车辆）
            </div>
            <el-table
              :data="pending"
              size="small"
              stripe
            >
              <el-table-column
                prop="applicantUsername"
                label="申请人"
                width="120"
              />
              <el-table-column
                prop="useDate"
                label="用车日期"
                width="120"
              />
              <el-table-column
                prop="destination"
                label="目的地"
                min-width="130"
              />
              <el-table-column
                prop="passengers"
                label="乘车数"
                width="80"
              />
              <el-table-column
                prop="reason"
                label="事由"
                min-width="130"
                show-overflow-tooltip
              />
              <el-table-column
                label="操作"
                width="90"
                fixed="right"
              >
                <template #default="{ row }">
                  <el-button
                    link
                    type="primary"
                    @click="openDispatch(row)"
                  >
                    派车
                  </el-button>
                </template>
              </el-table-column>
            </el-table>
          </div>
          <div class="bar">
            <el-button
              type="success"
              :icon="Plus"
              @click="openVehicle"
            >
              新增车辆
            </el-button>
            <span class="muted">档案 → 行车记录(含油耗) → 保养/年检预警</span>
          </div>
          <el-table
            v-loading="loading"
            :data="vehicles"
            stripe
          >
            <el-table-column
              prop="plateNo"
              label="车牌号"
              width="120"
            />
            <el-table-column
              prop="brand"
              label="品牌"
              width="100"
            />
            <el-table-column
              prop="model"
              label="型号"
              width="100"
            />
            <el-table-column
              label="状态"
              width="90"
            >
              <template #default="{ row }">
                <el-tag>{{ vehStatus(row.status) }}</el-tag>
              </template>
            </el-table-column>
            <el-table-column
              prop="nextMaintainAt"
              label="下次保养"
              width="120"
            />
            <el-table-column
              prop="nextInspectAt"
              label="下次年检"
              width="120"
            />
            <el-table-column
              label="操作"
              width="120"
              fixed="right"
            >
              <template #default="{ row }">
                <el-button
                  link
                  type="primary"
                  @click="openTrips(row)"
                >
                  行车记录
                </el-button>
              </template>
            </el-table-column>
          </el-table>
        </el-tab-pane>

        <!-- 日程（item18）-->
        <el-tab-pane
          label="个人日程"
          name="schedule"
        >
          <div class="bar">
            <el-button
              type="success"
              :icon="Plus"
              @click="openSchedule"
            >
              新增日程
            </el-button>
          </div>
          <el-table
            v-loading="loading"
            :data="schedules"
            stripe
          >
            <el-table-column
              prop="title"
              label="日程主题"
              min-width="160"
            />
            <el-table-column
              prop="startTime"
              label="开始"
              width="170"
            />
            <el-table-column
              prop="endTime"
              label="结束"
              width="170"
            />
            <el-table-column
              prop="location"
              label="地点"
              width="120"
            />
          </el-table>
        </el-tab-pane>

        <!-- 任务（item18）-->
        <el-tab-pane
          label="任务看板"
          name="task"
        >
          <div class="bar">
            <el-button
              type="success"
              :icon="Plus"
              @click="openTask"
            >
              分派任务
            </el-button>
            <span class="muted">进度更新 → 验收 → 逾期统计</span>
          </div>
          <el-table
            v-loading="loading"
            :data="tasks"
            stripe
          >
            <el-table-column
              prop="title"
              label="任务"
              min-width="160"
            />
            <el-table-column
              prop="assigneeName"
              label="承办人"
              width="110"
            />
            <el-table-column
              label="进度"
              width="160"
            >
              <template #default="{ row }">
                <el-progress
                  :percentage="row.progress"
                  :status="row.status === 'done' ? 'success' : undefined"
                />
              </template>
            </el-table-column>
            <el-table-column
              label="状态"
              width="90"
            >
              <template #default="{ row }">
                <el-tag :type="row.status === 'done' ? 'success' : 'info'">
                  {{ taskStatus(row.status) }}
                </el-tag>
              </template>
            </el-table-column>
            <el-table-column
              prop="dueDate"
              label="截止"
              width="120"
            />
            <el-table-column
              label="关联"
              width="120"
            >
              <template #default="{ row }">
                <el-tag
                  v-if="row.instanceId"
                  size="small"
                  type="primary"
                  effect="plain"
                  class="link-tag"
                  @click="goFlow(row.instanceId)"
                >
                  审批单
                </el-tag>
                <el-tag
                  v-if="row.attachmentId"
                  size="small"
                  type="success"
                  effect="plain"
                >
                  文档#{{ row.attachmentId }}
                </el-tag>
                <span v-if="!row.instanceId && !row.attachmentId">—</span>
              </template>
            </el-table-column>
            <el-table-column
              label="操作"
              width="180"
              fixed="right"
            >
              <template #default="{ row }">
                <el-button
                  v-if="row.status !== 'done'"
                  link
                  type="primary"
                  @click="setProgress(row)"
                >
                  进度
                </el-button>
                <el-button
                  v-if="row.status !== 'done'"
                  link
                  type="success"
                  @click="accept(row)"
                >
                  验收
                </el-button>
              </template>
            </el-table-column>
          </el-table>
        </el-tab-pane>
      </el-tabs>
    </el-card>

    <!-- 预约会议 -->
    <el-dialog
      v-model="meetingFormVisible"
      title="预约会议"
      width="500px"
    >
      <el-form
        :model="mForm"
        label-width="80px"
      >
        <el-form-item
          label="主题"
          required
        >
          <el-input v-model="mForm.title" />
        </el-form-item>
        <el-form-item
          label="会议室"
          required
        >
          <el-select
            v-model="mForm.roomId"
            placeholder="选择会议室"
            style="width:100%"
            @change="onRoom"
          >
            <el-option
              v-for="r in rooms"
              :key="r.id"
              :label="`${r.name}（${r.capacity}人）`"
              :value="r.id"
            />
          </el-select>
        </el-form-item>
        <el-form-item
          label="时间"
          required
        >
          <el-date-picker
            v-model="mForm.range"
            type="datetimerange"
            value-format="YYYY-MM-DD HH:mm"
            start-placeholder="开始"
            end-placeholder="结束"
            style="width:100%"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="meetingFormVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          @click="saveMeeting"
        >
          预约
        </el-button>
      </template>
    </el-dialog>

    <!-- 新增用品 -->
    <el-dialog
      v-model="supplyFormVisible"
      title="新增用品"
      width="460px"
    >
      <el-form
        :model="sForm"
        label-width="80px"
      >
        <el-form-item
          label="物料编号"
          required
        >
          <el-input v-model="sForm.sku" />
        </el-form-item>
        <el-form-item
          label="名称"
          required
        >
          <el-input v-model="sForm.name" />
        </el-form-item>
        <el-form-item label="类别">
          <el-input v-model="sForm.category" />
        </el-form-item>
        <el-form-item label="初始库存">
          <el-input-number
            v-model="sForm.stock"
            :min="0"
          />
        </el-form-item>
        <el-form-item label="预警阈值">
          <el-input-number
            v-model="sForm.lowThreshold"
            :min="0"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="supplyFormVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          @click="saveSupply"
        >
          保存
        </el-button>
      </template>
    </el-dialog>

    <!-- 申领 -->
    <el-dialog
      v-model="claimVisible"
      :title="`申领：${claimSup?.name || ''}`"
      width="400px"
    >
      <el-form label-width="80px">
        <el-form-item label="当前库存">
          {{ claimSup?.stock }} {{ claimSup?.unit }}
        </el-form-item>
        <el-form-item label="申领数量">
          <el-input-number
            v-model="claimQty"
            :min="1"
            :max="claimSup?.stock || 1"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="claimVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          @click="doClaim"
        >
          确认申领
        </el-button>
      </template>
    </el-dialog>

    <!-- 印章：新增 / 借用 / 记录 -->
    <el-dialog
      v-model="sealVisible"
      title="新增印章"
      width="440px"
    >
      <el-form
        :model="sealForm"
        label-width="80px"
      >
        <el-form-item
          label="名称"
          required
        >
          <el-input v-model="sealForm.name" />
        </el-form-item>
        <el-form-item label="类型">
          <el-input
            v-model="sealForm.sealType"
            placeholder="公章/合同章/财务章"
          />
        </el-form-item>
        <el-form-item label="保管人">
          <el-input v-model="sealForm.keeperName" />
        </el-form-item>
        <el-form-item label="存放">
          <el-input v-model="sealForm.location" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="sealVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          @click="saveSeal"
        >
          保存
        </el-button>
      </template>
    </el-dialog>
    <el-dialog
      v-model="borrowVisible"
      :title="`借用：${curSeal?.name || ''}`"
      width="440px"
    >
      <el-form
        :model="borrowForm"
        label-width="80px"
      >
        <el-form-item
          label="借用人"
          required
        >
          <el-input v-model="borrowForm.borrowerName" />
        </el-form-item>
        <el-form-item label="用途">
          <el-input
            v-model="borrowForm.purpose"
            type="textarea"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="borrowVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          @click="doBorrow"
        >
          确认借用
        </el-button>
      </template>
    </el-dialog>
    <el-dialog
      v-model="sealRecVisible"
      :title="`用印记录：${curSeal?.name || ''}`"
      width="560px"
    >
      <el-table
        :data="sealRecs"
        size="small"
        border
      >
        <el-table-column
          prop="borrowerName"
          label="借用人"
          width="100"
        />
        <el-table-column
          prop="purpose"
          label="用途"
        />
        <el-table-column
          prop="borrowAt"
          label="借出时间"
          width="160"
        />
        <el-table-column
          label="状态"
          width="80"
        >
          <template #default="{ row }">
            <el-tag
              :type="row.status === 'returned' ? 'info' : 'warning'"
              size="small"
            >
              {{ row.status === 'returned' ? '已归还' : '借用中' }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column
          label="关联申请"
          width="100"
        >
          <template #default="{ row }">
            <el-tag
              v-if="row.instanceId"
              type="success"
              size="small"
              effect="plain"
            >
              已溯源
            </el-tag>
            <span v-else>—</span>
          </template>
        </el-table-column>
      </el-table>
    </el-dialog>

    <!-- 用印登记（P3-E2 / item8）-->
    <el-dialog
      v-model="registerVisible"
      title="用印登记"
      width="460px"
    >
      <el-descriptions
        v-if="registerTarget"
        :column="1"
        border
        size="small"
        class="bar"
      >
        <el-descriptions-item label="申请人">
          {{ registerTarget.applicantUsername || '—' }}
        </el-descriptions-item>
        <el-descriptions-item label="用印文件">
          {{ registerTarget.fileName || '—' }}
        </el-descriptions-item>
        <el-descriptions-item label="份数">
          {{ registerTarget.copies ?? '—' }}
        </el-descriptions-item>
        <el-descriptions-item label="事由">
          {{ registerTarget.reason || '—' }}
        </el-descriptions-item>
      </el-descriptions>
      <el-form
        :model="registerForm"
        label-width="90px"
      >
        <el-form-item
          label="用印印章"
          required
        >
          <el-select
            v-model="registerForm.sealId"
            placeholder="选择印章"
            style="width:100%"
          >
            <el-option
              v-for="s in seals"
              :key="s.id"
              :label="`${s.name}${s.sealType ? '（' + s.sealType + '）' : ''}`"
              :value="s.id"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="用印文件ID">
          <el-input-number
            v-model="registerForm.fileAttachmentId"
            :min="1"
            placeholder="附件ID(可选)"
            controls-position="right"
            style="width:100%"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="registerVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="registering"
          @click="doRegisterUse"
        >
          确认登记
        </el-button>
      </template>
    </el-dialog>

    <!-- 车辆：新增 / 行车记录 -->
    <el-dialog
      v-model="vehicleVisible"
      title="新增车辆"
      width="460px"
    >
      <el-form
        :model="vehicleForm"
        label-width="90px"
      >
        <el-form-item
          label="车牌号"
          required
        >
          <el-input v-model="vehicleForm.plateNo" />
        </el-form-item>
        <el-form-item label="品牌">
          <el-input v-model="vehicleForm.brand" />
        </el-form-item>
        <el-form-item label="型号">
          <el-input v-model="vehicleForm.model" />
        </el-form-item>
        <el-form-item label="下次保养">
          <el-date-picker
            v-model="vehicleForm.nextMaintainAt"
            type="date"
            value-format="YYYY-MM-DD"
            style="width:100%"
          />
        </el-form-item>
        <el-form-item label="下次年检">
          <el-date-picker
            v-model="vehicleForm.nextInspectAt"
            type="date"
            value-format="YYYY-MM-DD"
            style="width:100%"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="vehicleVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          @click="saveVehicle"
        >
          保存
        </el-button>
      </template>
    </el-dialog>
    <!-- 派车指派（P3-D / item9）-->
    <el-dialog
      v-model="dispatchVisible"
      title="派车指派"
      width="460px"
    >
      <el-descriptions
        v-if="dispatchTarget"
        :column="1"
        border
        size="small"
        class="bar"
      >
        <el-descriptions-item label="申请人">
          {{ dispatchTarget.applicantUsername || '—' }}
        </el-descriptions-item>
        <el-descriptions-item label="用车日期">
          {{ dispatchTarget.useDate || '—' }}
        </el-descriptions-item>
        <el-descriptions-item label="目的地">
          {{ dispatchTarget.destination || '—' }}
        </el-descriptions-item>
        <el-descriptions-item label="乘车人数">
          {{ dispatchTarget.passengers ?? '—' }}
        </el-descriptions-item>
      </el-descriptions>
      <el-form
        :model="dispatchForm"
        label-width="90px"
      >
        <el-form-item
          label="指派车辆"
          required
        >
          <el-select
            v-model="dispatchForm.vehicleId"
            placeholder="选择可用车辆"
            style="width:100%"
            @change="onDispatchVehicle"
          >
            <el-option
              v-for="v in idleVehicles"
              :key="v.id"
              :label="`${v.plateNo}${v.model ? '（' + v.model + '）' : ''}`"
              :value="v.id"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="司机">
          <el-input
            v-model="dispatchForm.driverName"
            placeholder="默认取车辆登记司机，可改"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="dispatchVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          :loading="dispatching"
          @click="doDispatch"
        >
          确认派车
        </el-button>
      </template>
    </el-dialog>
    <el-dialog
      v-model="tripVisible"
      :title="`行车记录：${curVehicle?.plateNo || ''}`"
      width="640px"
    >
      <div class="bar">
        <el-button
          size="small"
          type="success"
          @click="openTripForm"
        >
          登记行车
        </el-button>
      </div>
      <el-table
        :data="trips"
        size="small"
        border
      >
        <el-table-column
          prop="useDate"
          label="用车日期"
          width="110"
        />
        <el-table-column
          prop="applicantName"
          label="用车人"
          width="90"
        />
        <el-table-column
          prop="driverName"
          label="司机"
          width="90"
        >
          <template #default="{ row }">
            {{ row.driverName || '—' }}
          </template>
        </el-table-column>
        <el-table-column
          prop="destination"
          label="目的地"
        />
        <el-table-column
          prop="startMileage"
          label="起始里程"
          width="90"
        />
        <el-table-column
          prop="endMileage"
          label="结束里程"
          width="90"
        />
        <el-table-column
          prop="fuelLiters"
          label="油耗(L)"
          width="80"
        />
      </el-table>
      <el-form
        v-if="tripFormVisible"
        :model="tripForm"
        inline
        class="trip-form"
      >
        <el-form-item label="日期">
          <el-date-picker
            v-model="tripForm.useDate"
            type="date"
            value-format="YYYY-MM-DD"
          />
        </el-form-item>
        <el-form-item label="用车人">
          <el-input
            v-model="tripForm.applicantName"
            style="width:100px"
          />
        </el-form-item>
        <el-form-item label="目的地">
          <el-input
            v-model="tripForm.destination"
            style="width:120px"
          />
        </el-form-item>
        <el-form-item label="起">
          <el-input-number
            v-model="tripForm.startMileage"
            :min="0"
            controls-position="right"
            style="width:100px"
          />
        </el-form-item>
        <el-form-item label="止">
          <el-input-number
            v-model="tripForm.endMileage"
            :min="0"
            controls-position="right"
            style="width:100px"
          />
        </el-form-item>
        <el-form-item label="油耗">
          <el-input-number
            v-model="tripForm.fuelLiters"
            :min="0"
            :precision="1"
            controls-position="right"
            style="width:100px"
          />
        </el-form-item>
        <el-form-item>
          <el-button
            type="primary"
            size="small"
            @click="saveTrip"
          >
            保存
          </el-button>
        </el-form-item>
      </el-form>
    </el-dialog>

    <!-- 日程：新增 -->
    <el-dialog
      v-model="schedVisible"
      title="新增日程"
      width="460px"
    >
      <el-form
        :model="schedForm"
        label-width="70px"
      >
        <el-form-item
          label="主题"
          required
        >
          <el-input v-model="schedForm.title" />
        </el-form-item>
        <el-form-item label="开始">
          <el-date-picker
            v-model="schedForm.startTime"
            type="datetime"
            value-format="YYYY-MM-DD HH:mm"
            style="width:100%"
          />
        </el-form-item>
        <el-form-item label="结束">
          <el-date-picker
            v-model="schedForm.endTime"
            type="datetime"
            value-format="YYYY-MM-DD HH:mm"
            style="width:100%"
          />
        </el-form-item>
        <el-form-item label="地点">
          <el-input v-model="schedForm.location" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="schedVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          @click="saveSchedule"
        >
          保存
        </el-button>
      </template>
    </el-dialog>

    <!-- 任务：分派 -->
    <el-dialog
      v-model="taskVisible"
      title="分派任务"
      width="460px"
    >
      <el-form
        :model="taskForm"
        label-width="80px"
      >
        <el-form-item
          label="任务标题"
          required
        >
          <el-input v-model="taskForm.title" />
        </el-form-item>
        <el-form-item label="承办人">
          <el-input v-model="taskForm.assigneeName" />
        </el-form-item>
        <el-form-item label="承办人ID">
          <el-input-number
            v-model="taskForm.assigneeId"
            :min="1"
          />
        </el-form-item>
        <el-form-item label="优先级">
          <el-select
            v-model="taskForm.priority"
            style="width:120px"
          >
            <el-option
              label="普通"
              value="normal"
            />
            <el-option
              label="紧急"
              value="high"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="截止">
          <el-date-picker
            v-model="taskForm.dueDate"
            type="date"
            value-format="YYYY-MM-DD"
            style="width:100%"
          />
        </el-form-item>
        <el-form-item label="关联审批单">
          <el-input
            v-model="taskForm.instanceId"
            placeholder="流程实例ID(可选，关联审批单)"
          />
        </el-form-item>
        <el-form-item label="关联文档">
          <el-input-number
            v-model="taskForm.attachmentId"
            :min="1"
            placeholder="文档/附件ID(可选)"
            controls-position="right"
            style="width:100%"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="taskVisible = false">
          取消
        </el-button>
        <el-button
          type="primary"
          @click="saveTask"
        >
          分派
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted, computed } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { Plus } from '@element-plus/icons-vue'
import { ElMessageBox } from 'element-plus'
import {
  officeApi,
  type Room,
  type Meeting,
  type Supply,
  type Seal,
  type SealBorrow,
  type SealUsePending,
  type Vehicle,
  type Trip,
  type PendingDispatch,
  type Schedule,
  type Task,
} from '@/api/office'

const tab = ref('meeting')
const loading = ref(false)
const stats = ref<any>({})
const rooms = ref<Room[]>([])
const meetings = ref<Meeting[]>([])
const supplies = ref<Supply[]>([])
const low = ref<Supply[]>([])

const statCards = computed(() => [
  { label: '会议室', value: stats.value.rooms ?? 0 },
  { label: '预约中会议', value: stats.value.bookedMeetings ?? 0 },
  { label: '用品种类', value: stats.value.supplies ?? 0 },
  { label: '低库存', value: stats.value.lowStock ?? 0 },
])

async function loadMeetings() {
  loading.value = true
  try {
    rooms.value = await officeApi.rooms()
    meetings.value = await officeApi.meetings()
    stats.value = await officeApi.stats()
  } finally { loading.value = false }
}
async function loadSupplies() {
  loading.value = true
  try {
    supplies.value = await officeApi.supplies()
    low.value = await officeApi.lowSupplies().catch(() => [])
    stats.value = await officeApi.stats()
  } finally { loading.value = false }
}
function onTab(name: string) {
  if (name === 'supply') loadSupplies()
  else if (name === 'seal') loadSeals()
  else if (name === 'vehicle') loadVehicles()
  else if (name === 'schedule') loadSchedules()
  else if (name === 'task') loadTasks()
  else loadMeetings()
}

// ── 印章 ──
const seals = ref<Seal[]>([])
const sealVisible = ref(false)
const sealForm = reactive<any>({})
const curSeal = ref<Seal | null>(null)
const borrowVisible = ref(false)
const borrowForm = reactive<any>({})
const sealRecVisible = ref(false)
const sealRecs = ref<SealBorrow[]>([])
async function loadSeals() {
  loading.value = true
  try {
    seals.value = await officeApi.seals()
    sealPending.value = await officeApi.sealUsePending().catch(() => [])
  } finally { loading.value = false }
}
// ── 用印登记（P3-E2）──
const sealPending = ref<SealUsePending[]>([])
const registerVisible = ref(false)
const registering = ref(false)
const registerTarget = ref<SealUsePending | null>(null)
const registerForm = reactive<{ sealId?: number; fileAttachmentId?: number }>({ sealId: undefined, fileAttachmentId: undefined })
function openRegisterUse(row: SealUsePending) {
  registerTarget.value = row
  Object.assign(registerForm, { sealId: undefined, fileAttachmentId: undefined })
  registerVisible.value = true
}
async function doRegisterUse() {
  if (!registerTarget.value || !registerForm.sealId) { ElMessage.warning('请选择印章'); return }
  registering.value = true
  try {
    await officeApi.registerSealUse({
      instanceId: registerTarget.value.instanceId,
      sealId: registerForm.sealId,
      fileAttachmentId: registerForm.fileAttachmentId,
    })
    ElMessage.success('用印登记成功')
    registerVisible.value = false
    loadSeals()
  } finally { registering.value = false }
}
function openSeal() { Object.assign(sealForm, { name: '', sealType: '', keeperName: '', location: '' }); sealVisible.value = true }
async function saveSeal() { if (!sealForm.name) { ElMessage.warning('名称必填'); return } await officeApi.createSeal(sealForm); ElMessage.success('已登记'); sealVisible.value = false; loadSeals() }
function openBorrow(row: Seal) { curSeal.value = row; Object.assign(borrowForm, { borrowerName: '', purpose: '' }); borrowVisible.value = true }
async function doBorrow() { if (!curSeal.value) return; await officeApi.borrowSeal(curSeal.value.id, borrowForm); ElMessage.success('已借出'); borrowVisible.value = false; loadSeals() }
async function returnS(row: Seal) { await officeApi.returnSeal(row.id); ElMessage.success('已归还'); loadSeals() }
async function openSealRec(row: Seal) { curSeal.value = row; sealRecs.value = await officeApi.sealRecords(row.id); sealRecVisible.value = true }

// ── 车辆 ──
const vehicles = ref<Vehicle[]>([])
const vAlert = ref<string[]>([])
const vehicleVisible = ref(false)
const vehicleForm = reactive<any>({})
const curVehicle = ref<Vehicle | null>(null)
const tripVisible = ref(false)
const trips = ref<Trip[]>([])
const tripFormVisible = ref(false)
const tripForm = reactive<any>({})
function vehStatus(s: string) { return ({ idle: '闲置', in_use: '使用中', repair: '维修', scrapped: '报废' } as any)[s] || s }
async function loadVehicles() {
  loading.value = true
  try {
    vehicles.value = await officeApi.vehicles()
    const a = await officeApi.vehicleAlerts().catch(() => ({ maintainDue: [], inspectDue: [] }))
    vAlert.value = [...(a.maintainDue || []), ...(a.inspectDue || [])].map(v => v.plateNo)
    pending.value = await officeApi.pendingDispatch().catch(() => [])
  } finally { loading.value = false }
}
// ── 派车（P3-D）──
const pending = ref<PendingDispatch[]>([])
const dispatchVisible = ref(false)
const dispatching = ref(false)
const dispatchTarget = ref<PendingDispatch | null>(null)
const dispatchForm = reactive<{ vehicleId?: number; driverName: string }>({ vehicleId: undefined, driverName: '' })
// 仅可派车辆（闲置）
const idleVehicles = computed(() => vehicles.value.filter(v => v.status === 'idle'))
function openDispatch(row: PendingDispatch) {
  dispatchTarget.value = row
  Object.assign(dispatchForm, { vehicleId: undefined, driverName: '' })
  dispatchVisible.value = true
}
function onDispatchVehicle(id: number) {
  dispatchForm.driverName = vehicles.value.find(v => v.id === id)?.driverName || ''
}
async function doDispatch() {
  if (!dispatchTarget.value || !dispatchForm.vehicleId) { ElMessage.warning('请选择车辆'); return }
  dispatching.value = true
  try {
    const r = await officeApi.dispatchVehicle({
      instanceId: dispatchTarget.value.instanceId,
      vehicleId: dispatchForm.vehicleId,
      driverName: dispatchForm.driverName || undefined,
    })
    ElMessage.success(`派车成功：${r.plateNo}${r.driverName ? ' / ' + r.driverName : ''}`)
    dispatchVisible.value = false
    loadVehicles()
  } finally { dispatching.value = false }
}
function openVehicle() { Object.assign(vehicleForm, { plateNo: '', brand: '', model: '', nextMaintainAt: '', nextInspectAt: '' }); vehicleVisible.value = true }
async function saveVehicle() { if (!vehicleForm.plateNo) { ElMessage.warning('车牌号必填'); return } await officeApi.createVehicle(vehicleForm); ElMessage.success('已录入'); vehicleVisible.value = false; loadVehicles() }
async function openTrips(row: Vehicle) { curVehicle.value = row; trips.value = await officeApi.trips(row.id); tripFormVisible.value = false; tripVisible.value = true }
function openTripForm() { Object.assign(tripForm, { useDate: '', applicantName: '', destination: '', startMileage: 0, endMileage: 0, fuelLiters: 0 }); tripFormVisible.value = true }
async function saveTrip() { if (!curVehicle.value) return; await officeApi.createTrip(curVehicle.value.id, tripForm); ElMessage.success('已登记'); trips.value = await officeApi.trips(curVehicle.value.id); tripFormVisible.value = false }

// ── 日程 ──
const schedules = ref<Schedule[]>([])
const schedVisible = ref(false)
const schedForm = reactive<any>({})
async function loadSchedules() { loading.value = true; try { schedules.value = await officeApi.schedules() } finally { loading.value = false } }
function openSchedule() { Object.assign(schedForm, { title: '', startTime: '', endTime: '', location: '' }); schedVisible.value = true }
async function saveSchedule() { if (!schedForm.title) { ElMessage.warning('主题必填'); return } await officeApi.createSchedule(schedForm); ElMessage.success('已新增'); schedVisible.value = false; loadSchedules() }

// ── 任务 ──
const tasks = ref<Task[]>([])
const taskVisible = ref(false)
const taskForm = reactive<any>({ priority: 'normal' })
function taskStatus(s: string) { return ({ todo: '待办', doing: '进行中', review: '待验收', done: '已完成' } as any)[s] || s }
async function loadTasks() { loading.value = true; try { tasks.value = await officeApi.tasks() } finally { loading.value = false } }
function openTask() { Object.assign(taskForm, { title: '', assigneeName: '', assigneeId: undefined, priority: 'normal', dueDate: '' }); taskVisible.value = true }
async function saveTask() { if (!taskForm.title) { ElMessage.warning('标题必填'); return } await officeApi.createTask(taskForm); ElMessage.success('已分派'); taskVisible.value = false; loadTasks() }
async function setProgress(row: Task) {
  const { value } = await ElMessageBox.prompt('更新进度(0-100)', '任务进度', { inputValue: String(row.progress), inputPattern: /^(100|[0-9]{1,2})$/, inputErrorMessage: '请输入 0-100' }).catch(() => ({ value: null }))
  if (value == null) return
  await officeApi.taskProgress(row.id, Number(value)); ElMessage.success('已更新'); loadTasks()
}
async function accept(row: Task) { await officeApi.acceptTask(row.id, '验收通过'); ElMessage.success('已验收'); loadTasks() }
// 关联审批单跳转（P3-E4）：到「我发起的」按实例查看
const router = useRouter()
function goFlow(instanceId: string) { router.push({ path: '/flow/started', query: { instanceId } }) }


// 会议
const meetingFormVisible = ref(false)
const mForm = reactive<any>({ range: [] })
function openMeeting() { mForm.title = ''; mForm.roomId = undefined; mForm.roomName = ''; mForm.range = []; meetingFormVisible.value = true }
function onRoom(id: number) { mForm.roomName = rooms.value.find(r => r.id === id)?.name ?? '' }
async function saveMeeting() {
  if (!mForm.title || !mForm.roomId || !mForm.range?.length) { ElMessage.warning('主题/会议室/时间必填'); return }
  try {
    await officeApi.createMeeting({ title: mForm.title, roomId: mForm.roomId, roomName: mForm.roomName, startTime: mForm.range[0], endTime: mForm.range[1] })
    ElMessage.success('预约成功'); meetingFormVisible.value = false; loadMeetings()
  } catch (e) { /* 冲突检测错误由拦截器提示 */ }
}
async function cancelM(row: Meeting) { await officeApi.cancelMeeting(row.id); ElMessage.success('已取消'); loadMeetings() }

// 用品
const supplyFormVisible = ref(false)
const sForm = reactive<any>({ stock: 0, lowThreshold: 10 })
function openSupply() { sForm.sku = ''; sForm.name = ''; sForm.category = ''; sForm.stock = 0; sForm.lowThreshold = 10; supplyFormVisible.value = true }
async function saveSupply() {
  if (!sForm.sku || !sForm.name) { ElMessage.warning('SKU/名称必填'); return }
  try { await officeApi.createSupply(sForm); ElMessage.success('已新增'); supplyFormVisible.value = false; loadSupplies() } catch (e) {}
}
const claimVisible = ref(false)
const claimSup = ref<Supply | null>(null)
const claimQty = ref(1)
function openClaim(row: Supply) { claimSup.value = row; claimQty.value = 1; claimVisible.value = true }
async function doClaim() {
  if (!claimSup.value) return
  try {
    const r = await officeApi.claimSupply(claimSup.value.id, claimQty.value)
    ElMessage.success(`申领成功，余 ${r.remaining}${r.lowStock ? '（已触发低库存预警）' : ''}`)
    claimVisible.value = false; loadSupplies()
  } catch (e) { /* 库存不足由拦截器提示 */ }
}

onMounted(loadMeetings)
</script>

<style scoped>
.office-page { display: flex; flex-direction: column; gap: 14px; }
.stat-cards { display: grid; grid-template-columns: repeat(4, 1fr); gap: 14px; }
.stat-card { text-align: center; }
.stat-val { font-size: 26px; font-weight: 700; color: var(--el-color-primary); }
.stat-label { color: var(--el-text-color-secondary); margin-top: 4px; }
.bar { display: flex; gap: 10px; align-items: center; margin-bottom: 12px; }
.muted { color: var(--el-text-color-secondary); font-size: 12px; }
.dispatch-box {
  margin-bottom: 14px; padding: 12px;
  border: 1px solid var(--el-color-warning-light-5);
  border-radius: 8px; background: var(--el-color-warning-light-9);
}
.dispatch-head { font-weight: 600; margin-bottom: 8px; color: var(--el-color-warning-dark-2); }
.link-tag { cursor: pointer; margin-right: 4px; }
</style>
