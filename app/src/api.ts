import { invoke } from "@tauri-apps/api/core";

export type CaptureState = "starting" | "present" | "locked" | "displayOff" | "suspended" | "unknown";

export interface LiveStatus {
  state: CaptureState;
  exe: string | null;
  active: boolean | null;
  call: boolean | null;
  lastSampleUtcMs: number | null;
  storageError: string | null;
  dbPath: string;
}

export interface Segment {
  id: number;
  startUtcMs: number;
  endUtcMs: number;
  durationUs: number;
  exe: string;
  title: string | null;
  active: boolean;
  call: boolean;
}

export interface DayView {
  day: string;
  dayStartUtcMs: number;
  dayEndUtcMs: number;
  segments: Segment[];
  sessionUs: number;
  activeUs: number;
}

export const getStatus = () => invoke<LiveStatus>("get_status");
export const getDay = (day: string) => invoke<DayView>("get_day", { day });
export const getAutostart = () => invoke<boolean>("get_autostart");
export const setAutostart = (enabled: boolean) => invoke<boolean>("set_autostart", { enabled });
