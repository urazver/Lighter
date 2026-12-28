export interface DiscoveredDevice {
  id: string;
  name: string;
  protocol: string;
  path: string;
  vid?: number | null;
  pid?: number | null;
  details: string;
  ledCountHint?: number | null;
}

export interface LedPoint {
  index: number;
  x: number;
  y: number;
}

export interface MonitorInfo {
  id: string;
  name: string;
  x: number;
  y: number;
  width: number;
  height: number;
  isPrimary: boolean;
}

export interface MonitorLayoutItem {
  monitorId: string;
  name: string;
  enabled: boolean;
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface AmbientPreset {
  id: string;
  name: string;
  brightness: number;
  smoothness: number;
  zoneDepth: number;
  saturation: number;
}

export interface AmbientConfig {
  brightness: number;
  smoothness: number;
  zoneDepth: number;
  saturation: number;
  maxHidPackets: number;
  ambientFloor: number;
  blackBarRemoval: boolean;
  whiteBalanceR: number;
  whiteBalanceG: number;
  whiteBalanceB: number;
  monitors: MonitorLayoutItem[];
  activePresetId: string | null;
  presets: AmbientPreset[];
}

export interface ColorRotationRule {
  id: string;
  timeOfDay: string;
  color: string;
}

export interface StaticConfig {
  color: string;
  brightness: number;
  timerEnabled: boolean;
  timerMode: 'interval' | 'clock';
  intervalHours: number;
  intervalMinutes: number;
  intervalSeconds: number;
  rotations: ColorRotationRule[];
}

export interface AnimationConfig {
  effect: 'pulse' | 'gradient' | 'audio';
  color: string;
  secondaryColor: string;
  brightness: number;
  speed: number;
  sensitivity: number;
}

export interface DeviceModeConfig {
  power: boolean;
  mode: 'ambient' | 'static' | 'animation';
  ambient: AmbientConfig;
  staticCfg: StaticConfig;
  animation: AnimationConfig;
}

export interface SideCounts {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

export interface DeviceConfig {
  id: string;
  name: string;
  protocol: string;
  path: string;
  enabled: boolean;
  ledCount: number;
  layoutPreset: string;
  startCorner?: 'bottom_left' | 'top_left' | 'top_right' | 'bottom_right';
  direction?: 'cw' | 'ccw';
  sides?: SideCounts;
  ledPoints: LedPoint[];
  modeConfig: DeviceModeConfig;
}

export interface Profile {
  id: string;
  name: string;
  controlAll: boolean;
  globalMode: DeviceModeConfig;
  devices: DeviceConfig[];
}

export interface AppSettings {
  language: 'ru' | 'en';
  autostart: boolean;
  minimizeToTray: boolean;
  turnOffOnSleep: boolean;
}

export interface AppStateConfig {
  onboarded: boolean;
  hasDevice: boolean;
  controlAll: boolean;
  selectedDeviceId: string | null;
  globalMode: DeviceModeConfig;
  devices: DeviceConfig[];
  profiles: Profile[];
  activeProfileId: string | null;
  settings: AppSettings;
}
