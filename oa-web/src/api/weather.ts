import http from './client'

export interface Weather {
  city: string
  temperature: number
  text: string        // 中文天气描述
  code: number        // WMO weather_code
  updatedAt: string
}

export interface CityOpt {
  name: string
  lat: number
  lon: number
}

// 预设常用城市（顶栏天气选择器用；name + 经纬度，选中后传后端拉天气）
export const PRESET_CITIES: CityOpt[] = [
  { name: '北京', lat: 39.9042, lon: 116.4074 },
  { name: '上海', lat: 31.2304, lon: 121.4737 },
  { name: '广州', lat: 23.1291, lon: 113.2644 },
  { name: '深圳', lat: 22.5431, lon: 114.0579 },
  { name: '成都', lat: 30.5728, lon: 104.0668 },
  { name: '杭州', lat: 30.2741, lon: 120.1551 },
  { name: '武汉', lat: 30.5928, lon: 114.3055 },
  { name: '西安', lat: 34.3416, lon: 108.9398 },
  { name: '南京', lat: 32.0603, lon: 118.7969 },
  { name: '重庆', lat: 29.5630, lon: 106.5516 },
  { name: '天津', lat: 39.1252, lon: 117.0200 },
  { name: '苏州', lat: 31.2989, lon: 120.5853 },
  { name: '长沙', lat: 28.2282, lon: 112.9388 },
  { name: '郑州', lat: 34.7466, lon: 113.6254 },
  { name: '青岛', lat: 36.0671, lon: 120.3826 },
  { name: '沈阳', lat: 41.8057, lon: 123.4315 },
  { name: '大连', lat: 38.9140, lon: 121.6147 },
  { name: '厦门', lat: 24.4798, lon: 118.0894 },
  { name: '昆明', lat: 25.0389, lon: 102.7183 },
  { name: '济南', lat: 36.6512, lon: 117.1201 },
  { name: '合肥', lat: 31.8206, lon: 117.2290 },
  { name: '福州', lat: 26.0745, lon: 119.2965 },
  { name: '哈尔滨', lat: 45.8038, lon: 126.5340 },
  { name: '香港', lat: 22.3193, lon: 114.1694 },
]

export const weatherApi = {
  // silent：外网不可达 / 降级时不弹 ElMessage，由顶栏组件自行隐藏
  current(params?: { lat?: number; lon?: number; city?: string }) {
    return http.get<any, Weather>('/weather/current', { params, silent: true })
  },
}
