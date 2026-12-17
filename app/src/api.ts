import { invoke } from "@tauri-apps/api/core";

export type CaptureState =
  | "starting"
  | "present"
  | "locked"
  | "displayOff"
  | "suspended"
  | "unknown"
  | "uncertain";

export interface LiveStatus {
  state: CaptureState;
  exe: string | null;
  active: boolean | null;
  call: boolean | null;
  private: boolean | null;
  pausedUntilUtcMs: number | null;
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
  private: boolean;
  domain: string | null;
}

export interface PrivacySettings {
  excludedApps: string[];
  excludedTitles: string[];
  pausedUntilUtcMs: number | null;
}

export type PauseChoice = "15m" | "1h" | "tomorrow";

export interface DayView {
  day: string;
  dayStartUtcMs: number;
  dayEndUtcMs: number;
  segments: Segment[];
  sessionUs: number;
  activeUs: number;
  unmeasuredUs: number;
}

export const getStatus = () => invoke<LiveStatus>("get_status");
export const getDay = (day: string) => invoke<DayView>("get_day", { day });
export const getAutostart = () => invoke<boolean>("get_autostart");
export const setAutostart = (enabled: boolean) => invoke<boolean>("set_autostart", { enabled });
export const getPrivacy = () => invoke<PrivacySettings>("get_privacy");
export const setExcludedApps = (apps: string[]) => invoke<PrivacySettings>("set_excluded_apps", { apps });
export const setExcludedTitles = (words: string[]) => invoke<PrivacySettings>("set_excluded_titles", { words });
export const pauseCapture = (choice: PauseChoice) => invoke<PrivacySettings>("pause_capture", { choice });
export const resumeCapture = () => invoke<PrivacySettings>("resume_capture");

export interface Project {
  id: number;
  name: string;
  color: string;
  keywords: string[];
  folders: string[];
  sites: string[];
}

export type ItemKind = "active" | "absence";
export type Target = { type: "project"; id: number } | { type: "pause" };

export interface ReviewItem {
  kind: ItemKind;
  startUtcMs: number;
  endUtcMs: number;
  durationUs: number;
  hint: string;
  mainExe: string | null;
  suggestion: { target: Target; reason: string } | null;
  assigned: Target | null;
}

export interface Band {
  startUtcMs: number;
  endUtcMs: number;
  kind: "project" | "todo" | "absence" | "pause" | "private" | "manual";
  projectId: number | null;
}

export interface ManualEntry {
  id: number;
  startUtcMs: number;
  endUtcMs: number;
  projectId: number;
}

export interface SourceStat {
  exe: string;
  activeUs: number;
  recognizedUs: number;
}

export interface SourceReport {
  days: string[];
  sources: SourceStat[];
}

export interface ProjectTotal {
  project: Project;
  recognizedUs: number;
  totalUs: number;
}

export interface Review {
  day: string;
  dayStartUtcMs: number;
  dayEndUtcMs: number;
  validatedUtcMs: number | null;
  activeUs: number;
  privateUs: number;
  unassignedUs: number;
  pauseUs: number;
  remaining: number;
  manualUs: number;
  items: ReviewItem[];
  bands: Band[];
  totals: ProjectTotal[];
  manual: ManualEntry[];
}

export const getReview = (day: string) => invoke<Review>("get_review", { day });
export const assignItem = (day: string, item: ReviewItem, target: Target) =>
  invoke<Review>("assign_item", { day, kind: item.kind, startUtcMs: item.startUtcMs, target });
export const acceptSuggestions = (day: string) => invoke<Review>("accept_suggestions", { day });
export const createProject = (name: string) => invoke<Project>("create_project", { name });
export const setProjectDetails = (id: number, keywords: string[], folders: string[], sites: string[]) =>
  invoke<Project[]>("set_project_details", { id, keywords, folders, sites });
export const validateDay = (day: string) => invoke<Review>("validate_day", { day });
export const reopenDay = (day: string) => invoke<Review>("reopen_day", { day });
export const addManualEntry = (day: string, startUtcMs: number, endUtcMs: number, projectId: number) =>
  invoke<Review>("add_manual_entry", { day, startUtcMs, endUtcMs, projectId });
export const deleteManualEntry = (day: string, id: number) => invoke<Review>("delete_manual_entry", { day, id });
export const getSourceStats = () => invoke<SourceReport>("get_source_stats");

export interface DailyReport {
  draft: string;
  saved: string | null;
  notes: string[];
}

export const getDailyReport = (day: string) => invoke<DailyReport>("get_daily_report", { day });
export const saveDailyReport = (day: string, text: string) => invoke<void>("save_daily_report", { day, text });

export interface NewProject {
  name: string;
  folders: string[];
  sites: string[];
}

export interface PastedProject extends NewProject {
  problem: string | null;
}

/** One day of the history: worked time is attributed time, never raw activity. */
export interface DayRhythm {
  day: string;
  validated: boolean;
  workedUs: number;
  unassignedUs: number;
  /** Measured activity of imported v0 history, without project. */
  v0Us: number;
  projects: { projectId: number; us: number }[];
}

/** Days of `[from, to]` (YYYY-MM-DD) with any capture; empty days are left out. */
export const getRhythm = (from: string, to: string) => invoke<DayRhythm[]>("get_rhythm", { from, to });

export const listProjects = () => invoke<Project[]>("list_projects");
export const previewProjects = (text: string) => invoke<PastedProject[]>("preview_projects", { text });
export const createProjects = (list: NewProject[]) => invoke<Project[]>("create_projects", { list });
export const renameProject = (id: number, name: string) => invoke<Project[]>("rename_project", { id, name });
export const listSubfolders = (path: string) => invoke<string[]>("list_subfolders", { path });
