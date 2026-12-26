import { invoke } from "@tauri-apps/api/core";
import type {
  AccuracyInput,
  Din5480CalcResponse,
  Din5480Input,
  DinPart2RowDto,
  GearCalcResponse,
  GearInput,
  HistoryPayload,
  InitialStateResponse,
  SpanPinCalcResponse,
  SpanPinInput,
  SplineCalcResponse,
  SplineInput,
  StdTablesPayload,
  StoreData,
} from "./types";

export const api = {
  getInitialState: () => invoke<InitialStateResponse>("get_initial_state"),
  calcGear: (input: GearInput, accInput: AccuracyInput) =>
    invoke<GearCalcResponse>("calc_gear", { input, accInput }),
  calcSpline: (input: SplineInput) =>
    invoke<SplineCalcResponse>("calc_spline", { input }),
  calcDin5480: (input: Din5480Input) =>
    invoke<Din5480CalcResponse>("calc_din5480", { input }),
  calcSpanPin: (input: SpanPinInput) =>
    invoke<SpanPinCalcResponse>("calc_span_pin", { input }),
  getDin5480Part2Rows: (m100: number) =>
    invoke<DinPart2RowDto[]>("get_din5480_part2_rows", { m100 }),
  getStdTables: () => invoke<StdTablesPayload>("get_std_tables"),
  saveReportFile: (defaultName: string, ext: string, content: string) =>
    invoke<string | null>("save_report_file", { defaultName, ext, content }),
  saveHistoryEntry: (summary: string, payload: HistoryPayload) =>
    invoke<StoreData>("save_history_entry", { summary, payload }),
  updateHistoryStore: (store: StoreData) =>
    invoke<void>("update_history_store", { store }),
};
