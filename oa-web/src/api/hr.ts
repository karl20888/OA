import http from './client'

export interface Employee {
  id: number
  userId?: number | null
  empNo: string
  realName: string
  gender: number
  idCard?: string | null
  birthDate?: string | null
  phone?: string | null
  email?: string | null
  education?: string | null
  school?: string | null
  major?: string | null
  deptId?: number | null
  deptName?: string | null
  position?: string | null
  hireDate?: string | null
  regularDate?: string | null
  status: string
  emergencyContact?: string | null
  address?: string | null
  remark?: string | null
  createdAt: string
  updatedAt: string
}

export interface EmpSearchReq {
  keyword?: string
  status?: string
  deptId?: number
  pageNo?: number
  pageSize?: number
}

export interface PageResult<T> {
  pageNo: number
  pageSize: number
  total: number
  records: T[]
}

export interface Contract {
  id: number
  employeeId: number
  empName?: string | null
  contractNo: string
  type: string
  startDate?: string | null
  endDate?: string | null
  status: string
  remark?: string | null
  createdAt: string
}

export interface Training {
  id: number
  name: string
  category?: string | null
  trainDate?: string | null
  trainer?: string | null
  status: string
  remark?: string | null
  createdAt: string
}

export interface Reward {
  id: number
  employeeId: number
  empName?: string | null
  type: string
  title: string
  reason?: string | null
  amount?: number | null
  rewardDate?: string | null
  remark?: string | null
  createdAt: string
}

export const EMP_STATUS: Record<string, string> = {
  active: '在职',
  probation: '试用',
  left: '离职',
}

export const CONTRACT_TYPE: Record<string, string> = {
  labor: '劳动合同',
  intern: '实习协议',
  partner: '合作合同',
  nda: '保密协议',
}

export const hrApi = {
  // 员工档案
  searchEmployees(req: EmpSearchReq = {}) {
    return http.post<any, PageResult<Employee>>('/hr/employees/search', req)
  },
  getEmployee(id: number) {
    return http.get<any, Employee>(`/hr/employees/${id}`)
  },
  createEmployee(req: Partial<Employee>) {
    return http.post<any, { id: number }>('/hr/employees', req)
  },
  updateEmployee(id: number, req: Partial<Employee>) {
    return http.put<any, { ok: boolean }>(`/hr/employees/${id}`, req)
  },
  removeEmployee(id: number) {
    return http.delete<any, { ok: boolean }>(`/hr/employees/${id}`)
  },
  // 合同
  contracts(employeeId?: number) {
    return http.get<any, Contract[]>('/hr/contracts', { params: employeeId ? { employeeId } : {} })
  },
  expiringContracts() {
    return http.get<any, Contract[]>('/hr/contracts/expiring')
  },
  // 合同到期提醒（P3-F2 / item12）：给关联员工账号发站内通知
  remindExpiring() {
    return http.post<any, { notified: number }>('/hr/contracts/remind-expiring')
  },
  // 员工批量导入（P3-F2 / item12）：前端解析 CSV 为行后提交
  importEmployees(rows: Partial<Employee>[]) {
    return http.post<any, { imported: number; skipped: number }>('/hr/employees/import', { rows })
  },
  createContract(req: Partial<Contract>) {
    return http.post<any, { id: number }>('/hr/contracts', req)
  },
  updateContract(id: number, req: Partial<Contract>) {
    return http.put<any, { ok: boolean }>(`/hr/contracts/${id}`, req)
  },
  removeContract(id: number) {
    return http.delete<any, { ok: boolean }>(`/hr/contracts/${id}`)
  },
  // 培训
  trainings() {
    return http.get<any, Training[]>('/hr/trainings')
  },
  createTraining(req: Partial<Training>) {
    return http.post<any, { id: number }>('/hr/trainings', req)
  },
  removeTraining(id: number) {
    return http.delete<any, { ok: boolean }>(`/hr/trainings/${id}`)
  },
  // 奖惩
  rewards(employeeId?: number) {
    return http.get<any, Reward[]>('/hr/rewards', { params: employeeId ? { employeeId } : {} })
  },
  createReward(req: Partial<Reward>) {
    return http.post<any, { id: number }>('/hr/rewards', req)
  },
  removeReward(id: number) {
    return http.delete<any, { ok: boolean }>(`/hr/rewards/${id}`)
  },
  // 合同续签 + 台账统计（item19）
  renewContract(id: number, req: { contractNo: string; startDate?: string; endDate?: string; remark?: string }) {
    return http.post<any, { ok: boolean }>(`/hr/contracts/${id}/renew`, req)
  },
  contractStats() {
    return http.get<any, any>('/hr/contracts/stats')
  },
  // 培训 报名/签到/考核（item20）
  enrollTraining(id: number, req: { employeeId: number; empName?: string }) {
    return http.post<any, { ok: boolean }>(`/hr/trainings/${id}/enroll`, req)
  },
  signinTraining(id: number, req: { employeeId: number; empName?: string }) {
    return http.post<any, { id: number }>(`/hr/trainings/${id}/signin`, req)
  },
  examTraining(id: number, req: { employeeId: number; empName?: string; score?: number }) {
    return http.post<any, { id: number; pass: boolean }>(`/hr/trainings/${id}/exam`, req)
  },
  trainingEnrolls(id: number) {
    return http.get<any, any[]>(`/hr/trainings/${id}/enrolls`)
  },
  // 奖惩 审批/统计（item21）
  approveReward(id: number) {
    return http.post<any, { ok: boolean }>(`/hr/rewards/${id}/approve`)
  },
  rewardStats() {
    return http.get<any, any>('/hr/rewards/stats')
  },
  // 考勤（item17）
  punch(req: { employeeId: number; empName?: string; source?: string }) {
    return http.post<any, { ok: boolean; action: string }>('/hr/attendance/punch', req)
  },
  attendanceSearch(employeeId?: number, month?: string) {
    return http.get<any, any[]>('/hr/attendance/search', { params: { employeeId, month } })
  },
  attendanceMonthly(month: string, employeeId?: number) {
    return http.get<any, any>('/hr/attendance/monthly', { params: { month, employeeId } })
  },
  attendanceAppeals() {
    return http.get<any, any[]>('/hr/attendance/appeals')
  },
  createAppeal(req: { employeeId: number; empName?: string; appealDate?: string; reason?: string }) {
    return http.post<any, { id: number }>('/hr/attendance/appeals', req)
  },
  approveAppeal(id: number) {
    return http.post<any, { ok: boolean }>(`/hr/attendance/appeals/${id}/approve`)
  },
  stats() {
    return http.get<any, any>('/hr/stats')
  },
}
