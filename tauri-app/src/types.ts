export type ModuleId = "Gear" | "Spline" | "Din5480" | "SpanPin";

// ==================== Gear (GB 10095) ====================
export type MeshType = "External" | "Internal";
export type ShiftMode = "ByShift" | "ByCenterDist";
export type HelixHand = "Right" | "Left";
export type RotationDir = "CW" | "CCW";
export type ForceInputMode = "PowerSpeed" | "TorqueSpeed";
export type AccuracyStandard = "Gb10095_1988" | "Gb10095_2022";
export type ToothThicknessCode = "C"|"D"|"E"|"F"|"G"|"H"|"J"|"K"|"L"|"M"|"N"|"P"|"R"|"S";
export type ToothToleranceCode = "C"|"D"|"E"|"F"|"G"|"H"|"J"|"K"|"L"|"M"|"N"|"P"|"R"|"S";

export interface ShaperCutterInput {
  enabled: boolean;
  z0: number;
  x0: number;
  ha0_star: number;
  c0_star: number;
}

export interface GearInput {
  mesh_type: MeshType;
  mn: number;
  z1: number;
  z2: number;
  alpha_n_deg: number;
  beta_deg: number;
  ha_star: number;
  c_star: number;
  b1: number;
  b2: number;
  shift_mode: ShiftMode;
  x1: number;
  x2: number;
  target_center_dist: number;
  custom_k1: number | null;
  custom_k2: number | null;
  custom_pin_d1: number | null;
  custom_pin_d2: number | null;
  shaper: ShaperCutterInput;
  force_mode: ForceInputMode;
  power_kw: number;
  torque_t1_nm: number;
  speed_n1_rpm: number;
  helix_hand_1: HelixHand;
  rotation_1: RotationDir;
}

export interface AccuracyInput {
  standard: AccuracyStandard;
  grade_g1: number;
  grade_g2: number;
  grade_g3: number;
  grade_fa: number;
  tooth_thickness_code: ToothThicknessCode;
  tooth_tol_code: ToothToleranceCode;
  manual_tooth_es: boolean;
  manual_ess1_um: number;
  manual_esi1_um: number;
  manual_ess2_um: number;
  manual_esi2_um: number;
}

export interface SingleGearResult {
  is_internal: boolean;
  z: number;
  x: number;
  b: number;
  d: number;
  db: number;
  dw: number;
  da: number;
  df: number;
  ha: number;
  hf: number;
  h: number;
  zv: number;
  x_min: number;
  sn: number;
  st: number;
  en: number;
  sc: number;
  hc: number;
  s_bar_c: number;
  h_bar_c: number;
  k: number;
  wk: number;
  wk_prev: number | null;
  wk_next: number;
  wk_min_width: number;
  pin_d_rec: number;
  pin_d: number;
  over_pins_m: number;
  pin_center_d: number;
  alpha_at_deg: number;
  s_an: number;
  s_at: number;
  max_sliding_ratio: number;
  tip_relief_um: number;
  tip_relief_height: number;
}

export interface ForceResult {
  torque_t1_nm: number;
  torque_t2_nm: number;
  speed_n1_rpm: number;
  speed_n2_rpm: number;
  power_kw: number;
  ft_n: number;
  fr_n: number;
  fa_n: number;
  fn_n: number;
  hand1: HelixHand;
  hand2: HelixHand;
  fa1_dir: string;
  fa2_dir: string;
  pitch_velocity_ms: number;
}

export interface ShaperCheckResult {
  center_dist_0: number;
  alpha_wt0_deg: number;
  tip_clearance_ok: boolean;
  involute_interference_ok: boolean;
  trochoid_interference_ok: boolean;
  notes: string[];
}

export interface EngineeringWarning {
  level: "Info" | "Warn" | "Error";
  text: string;
}

export interface GearResult {
  mesh_type: MeshType;
  mn: number;
  mt: number;
  alpha_n_deg: number;
  alpha_t_deg: number;
  alpha_wt_deg: number;
  beta_deg: number;
  beta_b_deg: number;
  pn: number;
  pt: number;
  pbn: number;
  pbt: number;
  ha_star: number;
  c_star: number;
  ratio_u: number;
  a_std: number;
  a_prime: number;
  x_sum: number;
  y: number;
  delta_y: number;
  clearance_1: number;
  clearance_2: number;
  eps_alpha: number;
  eps_beta: number;
  eps_gamma: number;
  b_eff: number;
  single_contact_note: string;
  g1: SingleGearResult;
  g2: SingleGearResult;
  shaper_check: ShaperCheckResult | null;
  forces: ForceResult;
  warnings: EngineeringWarning[];
}

export interface GearTolerance {
  label: string;
  d: number;
  b: number;
  fp_cum_um: number;
  fi_prime_tot: number;
  fr_um: number;
  fw_um: number;
  fi_dprime_tot: number;
  fpt_um: number;
  fpb_um: number;
  ff_um: number;
  fi_prime_one: number;
  fi_dprime_one: number;
  f_beta_um: number;
  ff_alpha_um: number;
  fh_alpha_um: number;
  ff_beta_um: number;
  fh_beta_um: number;
  fu_um: number;
  ess_um: number;
  esi_um: number;
  ews_um: number;
  ewi_um: number;
  ts_um: number;
  is_manual_es: boolean;
}

export interface AccuracyResult {
  standard: AccuracyStandard;
  grade_g1: number;
  grade_g2: number;
  grade_g3: number;
  grade_fa: number;
  designation: string;
  fa_center_um: number;
  g1: GearTolerance;
  g2: GearTolerance;
  note: string;
}

export interface GearCalcResponse {
  result: GearResult;
  acc: AccuracyResult;
  txt_report: string;
  csv_report: string;
  md_row_1: number;
  md_row_2: number;
}

// ==================== Spline (GB/T 3478) ====================
export type SplineStandard = "Gb3478_2008" | "Gb3478_1995" | "JasoD2001";
export type RootForm = "Flat" | "Fillet";
export type ExtFitClass = "H" | "F" | "E" | "D" | "Js" | "K";
export type JasoFitClass = "B" | "C" | "D" | "E" | "F" | "G";
export type LoadInputMode = "Torque" | "PowerSpeed";
export type FrGrade = "A" | "B" | "C" | "D";

export interface SplineInput {
  standard: SplineStandard;
  m: number;
  z: number;
  alpha_deg: number;
  root_form: RootForm;
  x: number;
  tol_grade: number;
  ext_fit: ExtFitClass;
  jaso_fit: JasoFitClass;
  fit_length: number;
  backlash_factor: number;
  fr_grade: FrGrade;
  use_std_lambda_len: boolean;
  custom_pin_int: number | null;
  custom_pin_ext: number | null;
  custom_k: number | null;
  load_mode: LoadInputMode;
  torque_nm: number;
  power_kw: number;
  speed_rpm: number;
  load_uneven_psi: number;
  sigma_s_mpa: number;
  is_sliding_under_load: boolean;
}

export interface StrengthResult {
  torque_nm: number;
  power_kw: number;
  speed_rpm: number;
  contact_height_mm: number;
  crush_stress_mpa: number;
  allow_crush_mpa: number;
  crush_sf: number;
  shear_stress_mpa: number;
  allow_shear_mpa: number;
  shear_sf: number;
  torsion_stress_mpa: number;
  crush_ok: boolean;
  shear_ok: boolean;
}

export interface SplineResult {
  standard: SplineStandard;
  m: number;
  z: number;
  alpha_deg: number;
  root_form: RootForm;
  x: number;
  designation_int: string;
  designation_ext: string;
  designation_pair: string;
  d: number;
  db: number;
  p: number;
  cf_mm: number;
  dei: number;
  dei_max: number;
  dii: number;
  dii_max: number;
  dii_it_grade: string;
  dfei_max: number;
  e_basic: number;
  ri_min_mm: number;
  dee: number;
  dee_min: number;
  die: number;
  die_min: number;
  dfee_min: number;
  s_basic: number;
  re_min_mm: number;
  esv_um: number;
  fp_mm: number;
  ff_mm: number;
  fbeta_mm: number;
  fbeta_actual_mm: number;
  fbeta_table22_um: number;
  total_tol_mm: number;
  mach_tol_mm: number;
  lambda_mm: number;
  ev_min: number;
  ev_max: number;
  e_min: number;
  e_max: number;
  sv_max: number;
  sv_min: number;
  s_max: number;
  s_min: number;
  cv_min_um: number;
  cv_max_um: number;
  c_eff_min_um: number;
  fr_table_val_mm: number;
  fr_b1_um: number;
  pin_int_rec: number;
  pin_int_formula_mm: number | null;
  pin_int: number;
  mi_basic: number;
  mi_max: number;
  mi_min: number;
  mi_coeff_k: number;
  pin_ext_rec: number;
  pin_ext_formula_mm: number | null;
  pin_ext: number;
  me_basic: number;
  me_max: number;
  me_min: number;
  me_coeff_k: number;
  k_span: number;
  wk_basic: number;
  wk_max: number;
  wk_min: number;
  wk_prev: number | null;
  wk_next: number;
  jaso_em_selected: string | null;
  jaso_ew_selected: string | null;
  strength: StrengthResult;
  warnings: string[];
}

export interface SplineCalcResponse {
  result: SplineResult;
  txt_report: string;
  csv_report: string;
}

// ==================== DIN 5480 ====================
export type DinPartType = "External" | "Internal";
export type DinShiftMode = "ByRefDiameter" | "ByShiftCoeff";
export type DinProcess = "Broach" | "Hob" | "Shaper" | "ColdRoll";
export type DinExtZone = "V"|"U"|"T"|"S"|"R"|"P"|"N"|"M"|"K"|"J"|"H"|"G"|"F"|"E"|"D"|"C"|"B"|"A";
export type DinIntZone = "F"|"G"|"H"|"J"|"K"|"M";

export interface Din5480Input {
  part_type: DinPartType;
  process: DinProcess;
  m: number;
  z: number;
  alpha_deg: number;
  beta_deg: number;
  ha_star: number;
  cn_star: number;
  shift_mode: DinShiftMode;
  d_ref: number;
  x_input: number;
  tol_grade: number;
  ext_zone: DinExtZone;
  int_zone: DinIntZone;
  manual_tol: boolean;
  manual_es_um: number;
  manual_total_tol_um: number;
  custom_k: number | null;
  custom_pin_d: number | null;
  fit_length: number;
  mate_tol_grade: number;
  mate_int_zone: DinIntZone;
  mate_ext_zone: DinExtZone;
}

export interface Din5480Result {
  part_type: DinPartType;
  process: DinProcess;
  designation: string;
  m: number;
  mt: number;
  z: number;
  alpha_deg: number;
  alpha_t_deg: number;
  beta_deg: number;
  beta_b_deg: number;
  ha_star: number;
  cn_star: number;
  d_ref: number;
  x: number;
  xm: number;
  d: number;
  db: number;
  ha: number;
  hf: number;
  h: number;
  da: number;
  df: number;
  df_theo: number;
  adf_mm: number;
  rho_f_mm: number;
  dff: number;
  c_fp_mm: number;
  cf_min_um: number;
  fr_rec_um: number;
  s_or_e_basic: number;
  tol_zone_str: string;
  es_basic_um: number;
  tg_um: number;
  t_act_um: number;
  t_eff_um: number;
  fp_single_um: number;
  fp_cum_um: number;
  f_alpha_um: number;
  f_beta_um: number;
  v_limit: number;
  act_ref: number;
  act_extreme: number;
  s_or_e_max: number;
  s_or_e_min: number;
  mate_zone_str: string;
  mate_v_limit: number;
  mate_act_ref: number;
  mate_act_extreme: number;
  k: number;
  wk_basic: number;
  wk_max: number;
  wk_min: number;
  ews_mm: number;
  ewi_mm: number;
  wk_prev: number | null;
  wk_next: number;
  pin_d_rec: number;
  pin_d_is_official: boolean;
  pin_d: number;
  m_basic: number;
  m_max: number;
  m_min: number;
  ems_mm: number;
  emi_mm: number;
  pin_center_d: number;
  contact_d: number;
  alpha_m_deg: number;
  a_star_m: number;
  contact_ok: boolean;
  warnings: string[];
}

export interface Din5480CalcResponse {
  result: Din5480Result;
  txt_report: string;
  csv_report: string;
  dev_col_idx: number;
  db_band_idx: number;
  mod_band_idx: number;
  tg_row_idx: number;
}

// ==================== Span / Pin ====================
export type GearKind = "External" | "Internal";
export type DeviationMode = "DirectThickness" | "ByCode" | "ByBacklash";

export interface SpanPinInput {
  kind: GearKind;
  mn: number;
  z: number;
  alpha_n_deg: number;
  beta_deg: number;
  x: number;
  ha_star: number;
  c_star: number;
  b: number;
  dev_mode: DeviationMode;
  direct_ess_mm: number;
  direct_esi_mm: number;
  es_code: ToothThicknessCode;
  ei_code: ToothToleranceCode;
  tol_grade: number;
  grade_g1: number;
  grade_g2: number;
  include_fr_in_wk: boolean;
  center_dist_a: number | null;
  fr_override_um: number | null;
  fw_override_um: number | null;
  jn_min_mm: number;
  jn_max_mm: number;
  custom_k: number | null;
  custom_pin_d: number | null;
  measured_wk: number | null;
  measured_m: number | null;
  source_note: string;
}

export interface ReverseCheck {
  measured: number;
  nominal: number;
  min_limit: number;
  max_limit: number;
  delta_meas_mm: number;
  delta_sn_mm: number;
  in_tolerance: boolean;
  status_text: string;
}

export interface SpanPinResult {
  kind: GearKind;
  mn: number;
  mt: number;
  z: number;
  alpha_n_deg: number;
  alpha_t_deg: number;
  beta_deg: number;
  beta_b_deg: number;
  x: number;
  d: number;
  db: number;
  da: number;
  df: number;
  sn_basic: number;
  ess_mm: number;
  esi_mm: number;
  fpt_um: number;
  fr_um: number;
  fw_um: number;
  ts_um: number;
  include_fr_in_wk: boolean;
  k: number;
  wk_basic: number;
  wk_max: number;
  wk_min: number;
  ews_mm: number;
  ewi_mm: number;
  ews_geom_mm: number;
  ewi_geom_mm: number;
  wk_prev: number | null;
  wk_next: number;
  wk_min_width: number;
  wk_contact_d: number;
  wk_contact_ok: boolean;
  pin_d_rec: number;
  pin_d: number;
  m_basic: number;
  m_max: number;
  m_min: number;
  ems_mm: number;
  emi_mm: number;
  pin_center_d: number;
  alpha_m_deg: number;
  contact_d: number;
  contact_ok: boolean;
  sens_k: number;
  rev_wk: ReverseCheck | null;
  rev_m: ReverseCheck | null;
  warnings: string[];
}

export interface SpanPinCalcResponse {
  result: SpanPinResult;
  txt_report: string;
  csv_report: string;
}

// ==================== History & Std Tables ====================
export type HistoryPayload =
  | { kind: "Gear"; input: GearInput; acc: AccuracyInput }
  | { kind: "Spline"; input: SplineInput }
  | { kind: "Din5480"; input: Din5480Input }
  | { kind: "SpanPin"; input: SpanPinInput };

export interface HistoryEntry {
  timestamp: string;
  summary: string;
  payload: HistoryPayload;
}

export interface SessionState {
  active_module: ModuleId;
  dark_mode: boolean;
  gear_input: GearInput;
  gear_acc: AccuracyInput;
  spline_input: SplineInput;
  din5480_input: Din5480Input;
  span_pin_input: SpanPinInput;
}

export interface StoreData {
  auto_restore: boolean;
  last_session: SessionState | null;
  entries: HistoryEntry[];
}

export interface InitialStateResponse {
  defaults: SessionState;
  store: StoreData;
  store_path: string;
  app_version: string;
  update_auto_check: boolean;
}

export interface UpdateState {
  auto_check: boolean;
  skipped_version: string | null;
  last_checked_at: string | null;
}

export interface UpdateCheckResponse {
  current_version: string;
  latest_version: string;
  has_update: boolean;
  mandatory: boolean;
  is_skipped: boolean;
  pub_date: string;
  notes: string;
  release_page: string;
  download_url: string;
  fallback_url: string | null;
  asset_filename: string;
  asset_size: number;
  asset_sha256: string;
  can_self_replace: boolean;
  auto_check: boolean;
}

export interface UpdateProgressEvent {
  stage: "downloading" | "verifying" | "applying" | "done" | "error";
  downloaded: number;
  total: number;
  percent: number;
  message: string;
}

export interface ApplyUpdateResult {
  mode: "restarted" | "downloaded_manual";
  target_path: string;
  message: string;
}

export interface DinPart2RowDto {
  db: number; z: number; d: number; db_circ: number; xm: number; e2: number;
  df2: number; adf2: number; dff2: number; da2: number;
  da1: number; dff1: number; df1: number; adf1: number;
  dm2: number; m2: number; a_star_m2: number;
  dm1: number; m1: number; a_star_m1: number;
  k: number; wk: number;
}

export interface StdTablesPayload {
  gb88_fp: { bound: number; vals: number[] }[];
  gb88_fw: { bound: number; vals: number[] }[];
  gb88_fbeta: { bound: number; vals: number[] }[];
  gb88_fa: { bound: number; vals: number[] }[];
  gb88_fr: number[][];
  gb88_ff: number[][];
  gb88_fpt: number[][];
  gb88_fpb: number[][];
  gb3478_t22_fbeta: number[][];
  gb3478_t23_esv: number[][];
  gb3478_t24_die: number[][][];
  gb3478_t25_it: number[][];
  gb3478_b1_fr: number[][][];
  din_t1_mods: number[];
  din_t1_rows: { db: number; cells: string[] }[];
  din_t2_mods: number[];
  din_t2_rows: { db: number; cells: string[] }[];
  din_t4_cfmin: number[][];
  din_t7_dev: { ext_code: string; int_code: string; vals: number[] }[];
  din_t7_tg: {
    tg: number; t_act: number; t_eff: number; f_p: number; fp_cum: number;
    f_alpha: number; f_beta_50: number; f_beta_100: number; f_beta_200: number;
  }[];
  din2_t1: { m: number; rho_f_min: string; rho_f_cold: string; a_star_wk: string }[];
}
