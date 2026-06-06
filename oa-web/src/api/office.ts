import http from './client'

export interface Room {
  id: number
  name: string
  location?: string | null
  capacity: number
  status: string
  createdAt: string
}

export interface Meeting {
  id: number
  roomId: number
  roomName?: string | null
  title: string
  startTime: string
  endTime: string
  organizerName?: string | null
  status: string
  remark?: string | null
  createdAt: string
}

export interface Supply {
  id: number
  sku: string
  name: string
  category?: string | null
  unit?: string | null
  stock: number
  lowThreshold: number
  createdAt: string
}

export const officeApi = {
  rooms() {
    return http.get<any, Room[]>('/office/rooms')
  },
  createRoom(req: Partial<Room>) {
    return http.post<any, { id: number }>('/office/rooms', req)
  },
  meetings(roomId?: number) {
    return http.get<any, Meeting[]>('/office/meetings', { params: roomId ? { roomId } : {} })
  },
  createMeeting(req: Partial<Meeting>) {
    return http.post<any, { id: number }>('/office/meetings', req)
  },
  cancelMeeting(id: number) {
    return http.post<any, { ok: boolean }>(`/office/meetings/${id}/cancel`)
  },
  supplies() {
    return http.get<any, Supply[]>('/office/supplies')
  },
  lowSupplies() {
    return http.get<any, Supply[]>('/office/supplies/low')
  },
  createSupply(req: Partial<Supply>) {
    return http.post<any, { id: number }>('/office/supplies', req)
  },
  claimSupply(id: number, qty: number, remark?: string) {
    return http.post<any, { ok: boolean; remaining: number; lowStock: boolean }>(`/office/supplies/${id}/claim`, { qty, remark })
  },
  stats() {
    return http.get<any, any>('/office/stats')
  },

  // ── 印章台账（item15）──
  seals() {
    return http.get<any, Seal[]>('/office/seals')
  },
  createSeal(req: Partial<Seal>) {
    return http.post<any, { id: number }>('/office/seals', req)
  },
  borrowSeal(id: number, req: { borrowerName?: string; purpose?: string }) {
    return http.post<any, { ok: boolean }>(`/office/seals/${id}/borrow`, req)
  },
  returnSeal(id: number) {
    return http.post<any, { ok: boolean }>(`/office/seals/${id}/return`)
  },
  sealRecords(id: number) {
    return http.get<any, SealBorrow[]>(`/office/seals/${id}/records`)
  },
  // ── 用印登记溯源（P3-E2 / item8）──
  sealUsePending() {
    return http.get<any, SealUsePending[]>('/office/seals/use-pending')
  },
  registerSealUse(req: { instanceId: string; sealId: number; fileAttachmentId?: number }) {
    return http.post<any, { registered: boolean }>('/office/seals/register-use', req)
  },

  // ── 车辆管理（item16）──
  vehicles() {
    return http.get<any, Vehicle[]>('/office/vehicles')
  },
  createVehicle(req: Partial<Vehicle>) {
    return http.post<any, { id: number }>('/office/vehicles', req)
  },
  vehicleAlerts() {
    return http.get<any, { maintainDue: Vehicle[]; inspectDue: Vehicle[] }>('/office/vehicles/alerts')
  },
  trips(id: number) {
    return http.get<any, Trip[]>(`/office/vehicles/${id}/trips`)
  },
  createTrip(id: number, req: Partial<Trip>) {
    return http.post<any, { id: number }>(`/office/vehicles/${id}/trips`, req)
  },
  // ── 派车流程（P3-D / item9）──
  pendingDispatch() {
    return http.get<any, PendingDispatch[]>('/office/vehicles/pending-dispatch')
  },
  dispatchVehicle(req: { instanceId: string; vehicleId: number; driverName?: string }) {
    return http.post<any, { dispatched: boolean; plateNo: string; driverName?: string }>('/office/vehicles/dispatch', req)
  },

  // ── 日程任务（item18）──
  schedules() {
    return http.get<any, Schedule[]>('/office/schedules')
  },
  createSchedule(req: Partial<Schedule>) {
    return http.post<any, { id: number }>('/office/schedules', req)
  },
  tasks() {
    return http.get<any, Task[]>('/office/tasks')
  },
  createTask(req: Partial<Task>) {
    return http.post<any, { id: number }>('/office/tasks', req)
  },
  taskProgress(id: number, progress: number) {
    return http.post<any, { ok: boolean; status: string }>(`/office/tasks/${id}/progress`, { progress })
  },
  acceptTask(id: number, remark?: string) {
    return http.post<any, { ok: boolean }>(`/office/tasks/${id}/accept`, { remark })
  },
  overdueTasks() {
    return http.get<any, { count: number; items: Task[] }>('/office/tasks/overdue')
  },
}

export interface Seal {
  id: number
  name: string
  sealType?: string | null
  keeperName?: string | null
  status: string
  location?: string | null
  remark?: string | null
  createdAt: string
}
export interface SealBorrow {
  id: number
  borrowerName?: string | null
  purpose?: string | null
  borrowAt: string
  returnedAt?: string | null
  status: string
  instanceId?: string | null
  fileAttachmentId?: number | null
}
// 待用印登记（已批准用印申请，尚未登记到印章）
export interface SealUsePending {
  id: number
  instanceId: string
  applicantUsername?: string | null
  sealType?: string | null
  fileName?: string | null
  copies?: number | null
  reason?: string | null
  approvedAt: string
}
export interface Vehicle {
  id: number
  plateNo: string
  brand?: string | null
  model?: string | null
  vehicleType?: string | null
  status: string
  driverName?: string | null
  nextMaintainAt?: string | null
  nextInspectAt?: string | null
  remark?: string | null
  createdAt: string
}
export interface Trip {
  id: number
  vehicleId: number
  applicantName?: string | null
  useDate?: string | null
  destination?: string | null
  startMileage?: number | null
  endMileage?: number | null
  fuelLiters?: number | null
  driverName?: string | null
  instanceId?: string | null
  createdAt: string
}
// 待派车（已批准用车申请，尚未指派车辆）
export interface PendingDispatch {
  id: number
  instanceId: string
  applicantUsername?: string | null
  useDate?: string | null
  destination?: string | null
  passengers?: number | null
  reason?: string | null
  approvedAt: string
}
export interface Schedule {
  id: number
  ownerName?: string | null
  title: string
  startTime?: string | null
  endTime?: string | null
  location?: string | null
  content?: string | null
  status: string
  createdAt: string
}
export interface Task {
  id: number
  title: string
  assignerName?: string | null
  assigneeId?: number | null
  assigneeName?: string | null
  priority: string
  progress: number
  status: string
  dueDate?: string | null
  instanceId?: string | null
  attachmentId?: number | null
  acceptRemark?: string | null
  createdAt: string
}
