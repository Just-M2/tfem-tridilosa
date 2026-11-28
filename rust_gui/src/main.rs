// ============================================================================
// TFEM (Tridilosa Finite Element & Matrix Analyzer)
// Motor Gráfico CAD 3D Interactivo en Rust + Servidor Persistente en JULIA
// Soporta Dibujo Libre de Nodos, Líneas (Barras) y Módulos 3D (Piñas)
// con Recálculo Automático en Tiempo Real (< 10 ms) ante cada cambio.
// ============================================================================

use eframe::egui;
use egui::{Color32, Pos2, Rect, Sense, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeData {
    pub id: usize,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub layer: String,
    pub is_support: bool,
    pub load_z_kg: f64,
    pub ux_mm: f64,
    pub uy_mm: f64,
    pub uz_mm: f64,
    pub rz_kg: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BarData {
    pub id: usize,
    pub node_i: usize,
    pub node_j: usize,
    pub role: String,
    pub module_x: usize,
    pub module_y: usize,
    pub length_cm: f64,
    pub real_cut_cm: f64,
    pub plate_trace_cm: f64,
    pub axial_fem_kg: f64,
    pub axial_hcm_kg: f64,
    pub state: String,
    pub profile: String,
    pub area_cm2: f64,
    pub weight_kg: f64,
    pub kl_r: f64,
    pub capacity_kg: f64,
    pub dc_ratio: f64,
    pub passes: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TridilosaModelReport {
    pub status: String,
    pub solve_time_ms: f64,
    pub topology_type: String,
    pub span_x: f64,
    pub span_y: f64,
    pub depth_h: f64,
    pub modules_x: usize,
    pub modules_y: usize,
    pub num_layers: usize,
    pub module_len_x: f64,
    pub module_wid_y: f64,
    pub diag_len_m: f64,
    pub secant_ratio: f64,
    pub secant_ok: bool,
    pub max_deflection_mm: f64,
    pub allowable_deflection_mm: f64,
    pub deflection_ok: bool,
    pub composite_inertia_cm4: f64,
    pub net_steel_weight_kg: f64,
    pub gross_steel_weight_kg: f64,
    pub steel_kg_m2: f64,
    pub concrete_volume_m3: f64,
    pub num_plates: usize,
    pub plates_weight_kg: f64,
    pub nodes: Vec<NodeData>,
    pub bars: Vec<BarData>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DrawTool {
    SelectOrbit,
    DrawNode,
    DrawBar,
    DrawModule,
    ToggleSupport,
    AssignLoad,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WorkplaneZ {
    TopChord,
    BottomChord,
    MidLayer,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColorMode {
    ByRole,
    ByStressState,
    ByTrafficLightDC,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BottomTab {
    HcmVsFem,
    WorkshopCuts,
    QuantificationBom,
}

#[derive(Debug, Clone)]
pub enum SolverRequest {
    Parametric {
        topology_type: String,
        span_x: f64,
        span_y: f64,
        depth_h: f64,
        modules_x: usize,
        modules_y: usize,
        support_mode: String,
        dead_load: f64,
        live_load: f64,
        profile_family: String,
        auto_design: bool,
    },
    Custom {
        topology_type: String,
        depth_h: f64,
        module_len_x: f64,
        module_wid_y: f64,
        dead_load: f64,
        live_load: f64,
        profile_family: String,
        auto_design: bool,
        nodes: Vec<NodeData>,
        bars: Vec<BarData>,
    },
}

pub struct SolverResponse {
    pub report: Result<TridilosaModelReport, String>,
}

pub struct TfemApp {
    // Parámetros globales de generación y análisis en Julia
    pub topology_type: String,
    pub span_x: f64,
    pub span_y: f64,
    pub depth_h: f64,
    pub modules_x: usize,
    pub modules_y: usize,
    pub support_mode: String,
    pub dead_load_kg_m2: f64,
    pub live_load_kg_m2: f64,
    pub profile_family: String,
    pub auto_design: bool,

    // Herramientas interactivas de dibujo CAD 3D
    pub active_tool: DrawTool,
    pub workplane_z: WorkplaneZ,
    pub custom_z_m: f64,
    pub grid_step_x: f64,
    pub grid_step_y: f64,
    pub snap_to_grid: bool,
    pub show_work_grid: bool,
    pub new_node_is_support: bool,
    pub new_node_load_z_kg: f64,
    pub manual_node_x: f64,
    pub manual_node_y: f64,
    pub manual_node_z: f64,
    pub new_bar_role: String, // "AUTO", "d", "cs", "ts", "ci", "ti", "v"
    pub bar_start_node_id: Option<usize>,

    // Estado del Visor 3D (Cámara orbital estilo ETABS)
    pub yaw_rad: f32,
    pub pitch_rad: f32,
    pub zoom: f32,
    pub pan_offset: Vec2,
    pub show_deformed: bool,
    pub deform_scale: f64,
    pub color_mode: ColorMode,

    // Filtros de capas (Layers)
    pub show_nodes: bool,
    pub show_supports: bool,
    pub show_top_chord: bool,
    pub show_bottom_chord: bool,
    pub show_diagonals: bool,
    pub show_verticals: bool,
    pub show_concrete_slab: bool,

    // Interacción, cursores 3D y selección
    pub selected_bar_id: Option<usize>,
    pub selected_node_id: Option<usize>,
    pub hovered_bar_id: Option<usize>,
    pub hovered_node_id: Option<usize>,
    pub snapped_3d_cursor: Option<(f64, f64, f64)>,

    pub bottom_tab: BottomTab,
    pub status_msg: String,
    pub is_solving: bool,
    pub report: Option<TridilosaModelReport>,
    pub first_frame: bool,

    // Canal asíncrono con el demonio persistente de Julia
    pub solver_tx: Sender<SolverRequest>,
    pub solver_rx: Receiver<SolverResponse>,
}

impl Default for TfemApp {
    fn default() -> Self {
        let (req_tx, req_rx) = mpsc::channel::<SolverRequest>();
        let (res_tx, res_rx) = mpsc::channel::<SolverResponse>();

        Self::spawn_julia_daemon_worker(req_rx, res_tx);

        let mut app = Self {
            topology_type: "V".to_string(),
            span_x: 10.0,
            span_y: 5.0,
            depth_h: 0.70,
            modules_x: 10,
            modules_y: 5,
            support_mode: "ENDS_X".to_string(),
            dead_load_kg_m2: 250.0,
            live_load_kg_m2: 250.0,
            profile_family: "ANGLE".to_string(),
            auto_design: true,

            active_tool: DrawTool::SelectOrbit,
            workplane_z: WorkplaneZ::TopChord,
            custom_z_m: 0.70,
            grid_step_x: 1.0,
            grid_step_y: 1.0,
            snap_to_grid: true,
            show_work_grid: true,
            new_node_is_support: false,
            new_node_load_z_kg: -250.0,
            manual_node_x: 0.0,
            manual_node_y: 0.0,
            manual_node_z: 0.70,
            new_bar_role: "AUTO".to_string(),
            bar_start_node_id: None,

            yaw_rad: -0.65,
            pitch_rad: 0.48,
            zoom: 52.0,
            pan_offset: Vec2::ZERO,
            show_deformed: false,
            deform_scale: 25.0,
            color_mode: ColorMode::ByRole,

            show_nodes: true,
            show_supports: true,
            show_top_chord: true,
            show_bottom_chord: true,
            show_diagonals: true,
            show_verticals: true,
            show_concrete_slab: true,

            selected_bar_id: Some(1),
            selected_node_id: None,
            hovered_bar_id: None,
            hovered_node_id: None,
            snapped_3d_cursor: None,

            bottom_tab: BottomTab::HcmVsFem,
            status_msg: "Iniciando servidor de cálculo automático en Julia...".to_string(),
            is_solving: false,
            report: None,
            first_frame: true,

            solver_tx: req_tx,
            solver_rx: res_rx,
        };

        app.load_default_or_solve();
        app
    }
}

impl TfemApp {
    fn get_workspace_dir() -> PathBuf {
        let current = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        if current.join("julia_engine").exists() {
            return current;
        } else if let Some(parent) = current.parent() {
            if parent.join("julia_engine").exists() {
                return parent.to_path_buf();
            }
        }
        PathBuf::from(r"c:\Users\yelts\Desktop\TFEM")
    }

    /// Hilo persistente que mantiene vivo a `julia daemon_server.jl` en segundo plano
    /// para resolver cada modificación de dibujo o parámetro en ~5 ms sin abrir consolas.
    fn spawn_julia_daemon_worker(
        rx: Receiver<SolverRequest>,
        tx: Sender<SolverResponse>,
    ) {
        thread::spawn(move || {
            let ws = Self::get_workspace_dir();
            let daemon_script = ws.join("julia_engine").join("daemon_server.jl");
            let cli_script = ws.join("julia_engine").join("cli_solve.jl");
            let out_json = ws.join("julia_engine").join("active_model.json");
            let custom_tsv = ws.join("julia_engine").join("custom_topology.tsv");

            // Iniciar proceso persistente de Julia sin ventana de consola
            let mut cmd = Command::new("julia");
            cmd.arg("--startup-file=no")
                .arg(daemon_script.to_str().unwrap_or(""))
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null());

            #[cfg(target_os = "windows")]
            {
                cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
            }

            let mut daemon_child = cmd.spawn().ok();
            let mut daemon_stdin = daemon_child.as_mut().and_then(|c| c.stdin.take());
            let mut daemon_reader = daemon_child
                .as_mut()
                .and_then(|c| c.stdout.take())
                .map(BufReader::new);

            // Esperar la señal READY del demonio de Julia
            if let Some(reader) = daemon_reader.as_mut() {
                let mut ready_line = String::new();
                let _ = reader.read_line(&mut ready_line);
            }

            while let Ok(first_req) = rx.recv() {
                // Coalescer peticiones: si el usuario arrastró un control o dibujó rápido,
                // procesamos directamente el estado más reciente en la cola.
                let mut latest_req = first_req;
                while let Ok(newer) = rx.try_recv() {
                    latest_req = newer;
                }

                let command_line = match &latest_req {
                    SolverRequest::Parametric {
                        topology_type,
                        span_x,
                        span_y,
                        depth_h,
                        modules_x,
                        modules_y,
                        support_mode,
                        dead_load,
                        live_load,
                        profile_family,
                        auto_design,
                    } => {
                        format!(
                            "PARAMETRIC|{}|{}|{:.4}|{:.4}|{:.4}|{}|{}|{}|{:.2}|{:.2}|{}|{}\n",
                            out_json.to_str().unwrap_or(""),
                            topology_type,
                            span_x,
                            span_y,
                            depth_h,
                            modules_x,
                            modules_y,
                            support_mode,
                            dead_load,
                            live_load,
                            profile_family,
                            if *auto_design { "true" } else { "false" }
                        )
                    }
                    SolverRequest::Custom {
                        topology_type,
                        depth_h,
                        module_len_x,
                        module_wid_y,
                        dead_load,
                        live_load,
                        profile_family,
                        auto_design,
                        nodes,
                        bars,
                    } => {
                        // Si no hay nodos o barras aún, devolver reporte vacío instantáneo sin llamar a disco
                        if nodes.is_empty() || bars.is_empty() {
                            let empty_rep = TridilosaModelReport {
                                status: "DRAWING".to_string(),
                                solve_time_ms: 0.1,
                                topology_type: topology_type.clone(),
                                span_x: (module_len_x * 6.0).max(4.0),
                                span_y: (module_wid_y * 4.0).max(4.0),
                                depth_h: *depth_h,
                                modules_x: 6,
                                modules_y: 4,
                                num_layers: 1,
                                module_len_x: *module_len_x,
                                module_wid_y: *module_wid_y,
                                diag_len_m: ((0.5 * module_len_x).powi(2)
                                    + (0.5 * module_wid_y).powi(2)
                                    + depth_h.powi(2))
                                .sqrt(),
                                secant_ratio: ((0.5 * module_len_x).powi(2)
                                    + (0.5 * module_wid_y).powi(2)
                                    + depth_h.powi(2))
                                .sqrt()
                                    / depth_h.max(0.1),
                                secant_ok: true,
                                max_deflection_mm: 0.0,
                                allowable_deflection_mm: 25.0,
                                deflection_ok: true,
                                composite_inertia_cm4: 0.0,
                                net_steel_weight_kg: 0.0,
                                gross_steel_weight_kg: 0.0,
                                steel_kg_m2: 0.0,
                                concrete_volume_m3: 0.0,
                                num_plates: nodes.len(),
                                plates_weight_kg: nodes.len() as f64 * 0.3735,
                                nodes: nodes.clone(),
                                bars: bars.clone(),
                            };
                            let _ = tx.send(SolverResponse {
                                report: Ok(empty_rep),
                            });
                            continue;
                        }

                        // Escribir topología personalizada al archivo TSV
                        let mut tsv = String::with_capacity(nodes.len() * 64 + bars.len() * 64 + 128);
                        tsv.push_str(&format!(
                            "META\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.2}\t{:.2}\t{}\t{}\n",
                            topology_type,
                            depth_h,
                            module_len_x,
                            module_wid_y,
                            dead_load,
                            live_load,
                            profile_family,
                            if *auto_design { "true" } else { "false" }
                        ));
                        for (idx, n) in nodes.iter().enumerate() {
                            tsv.push_str(&format!(
                                "NODE\t{}\t{:.4}\t{:.4}\t{:.4}\t{}\t{}\t{:.2}\n",
                                idx + 1,
                                n.x,
                                n.y,
                                n.z,
                                n.layer,
                                if n.is_support { "true" } else { "false" },
                                n.load_z_kg
                            ));
                        }
                        for (idx, b) in bars.iter().enumerate() {
                            tsv.push_str(&format!(
                                "BAR\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\n",
                                idx + 1,
                                b.node_i,
                                b.node_j,
                                b.role,
                                b.module_x,
                                b.module_y,
                                if b.profile.is_empty() {
                                    "1\" x 1/8\""
                                } else {
                                    &b.profile
                                },
                                b.area_cm2.max(1.48)
                            ));
                        }
                        let _ = fs::write(&custom_tsv, tsv);

                        format!(
                            "CUSTOM|{}|{}\n",
                            custom_tsv.to_str().unwrap_or(""),
                            out_json.to_str().unwrap_or("")
                        )
                    }
                };

                let mut solved_via_daemon = false;
                if let (Some(stdin), Some(reader)) = (daemon_stdin.as_mut(), daemon_reader.as_mut())
                {
                    if stdin.write_all(command_line.as_bytes()).is_ok() && stdin.flush().is_ok() {
                        let mut resp_line = String::new();
                        if reader.read_line(&mut resp_line).is_ok() && resp_line.starts_with("OK|")
                        {
                            solved_via_daemon = true;
                        }
                    }
                }

                // Fallback por CLI si el demonio aún no respondía
                if !solved_via_daemon {
                    let mut fallback = Command::new("julia");
                    fallback.arg("--startup-file=no").arg(cli_script.to_str().unwrap_or(""));
                    #[cfg(target_os = "windows")]
                    {
                        fallback.creation_flags(0x08000000);
                    }
                    match &latest_req {
                        SolverRequest::Parametric {
                            topology_type,
                            span_x,
                            span_y,
                            depth_h,
                            modules_x,
                            modules_y,
                            support_mode,
                            dead_load,
                            live_load,
                            profile_family,
                            auto_design,
                        } => {
                            fallback
                                .arg(out_json.to_str().unwrap_or(""))
                                .arg(topology_type)
                                .arg(format!("{:.4}", span_x))
                                .arg(format!("{:.4}", span_y))
                                .arg(format!("{:.4}", depth_h))
                                .arg(modules_x.to_string())
                                .arg(modules_y.to_string())
                                .arg(support_mode)
                                .arg(format!("{:.2}", dead_load))
                                .arg(format!("{:.2}", live_load))
                                .arg(profile_family)
                                .arg(if *auto_design { "true" } else { "false" });
                        }
                        SolverRequest::Custom { .. } => {
                            fallback
                                .arg(out_json.to_str().unwrap_or(""))
                                .arg("CUSTOM_TSV")
                                .arg(custom_tsv.to_str().unwrap_or(""));
                        }
                    }
                    let _ = fallback.output();
                }

                // Leer el JSON resultante y enviarlo a la GUI
                match fs::read_to_string(&out_json) {
                    Ok(content) => match serde_json::from_str::<TridilosaModelReport>(&content) {
                        Ok(rep) => {
                            let _ = tx.send(SolverResponse { report: Ok(rep) });
                        }
                        Err(e) => {
                            let _ = tx.send(SolverResponse {
                                report: Err(format!("Error al parsear JSON: {}", e)),
                            });
                        }
                    },
                    Err(e) => {
                        let _ = tx.send(SolverResponse {
                            report: Err(format!("No se pudo leer resultado de Julia: {}", e)),
                        });
                    }
                }
            }
        });
    }

    pub fn load_default_or_solve(&mut self) {
        let ws = Self::get_workspace_dir();
        let json_path = ws.join("julia_engine").join("default_model.json");
        if json_path.exists() {
            if let Ok(content) = fs::read_to_string(&json_path) {
                if let Ok(rep) = serde_json::from_str::<TridilosaModelReport>(&content) {
                    self.grid_step_x = rep.module_len_x;
                    self.grid_step_y = rep.module_wid_y;
                    self.status_msg = format!(
                        "Auto-Cálculo Activo | Nodos: {} | Barras: {} | Flecha: {:.2} mm",
                        rep.nodes.len(),
                        rep.bars.len(),
                        rep.max_deflection_mm
                    );
                    self.report = Some(rep);
                    return;
                }
            }
        }
        self.trigger_parametric_solve();
    }

    /// Dispara regeneración paramétrica automática en Julia (sin bloquear la GUI)
    pub fn trigger_parametric_solve(&mut self) {
        self.grid_step_x = (self.span_x / self.modules_x.max(1) as f64).max(0.25);
        self.grid_step_y = (self.span_y / self.modules_y.max(1) as f64).max(0.25);
        self.is_solving = true;
        self.status_msg = "Calculando automáticamente en motor Julia 3D...".to_string();
        let _ = self.solver_tx.send(SolverRequest::Parametric {
            topology_type: self.topology_type.clone(),
            span_x: self.span_x,
            span_y: self.span_y,
            depth_h: self.depth_h,
            modules_x: self.modules_x,
            modules_y: self.modules_y,
            support_mode: self.support_mode.clone(),
            dead_load: self.dead_load_kg_m2,
            live_load: self.live_load_kg_m2,
            profile_family: self.profile_family.clone(),
            auto_design: self.auto_design,
        });
    }

    /// Dispara análisis 3D automático sobre la topología personalizada actual (nodos, barras y módulos dibujados)
    pub fn trigger_custom_solve(&mut self) {
        if let Some(rep) = &mut self.report {
            // Re-indexar IDs contiguos 1..N para garantizar integridad de la matriz de rigidez
            for (idx, n) in rep.nodes.iter_mut().enumerate() {
                n.id = idx + 1;
            }
            for (idx, b) in rep.bars.iter_mut().enumerate() {
                b.id = idx + 1;
            }

            self.is_solving = true;
            self.status_msg = "Auto-calculando cambios de geometría/cargas en Julia...".to_string();
            let _ = self.solver_tx.send(SolverRequest::Custom {
                topology_type: rep.topology_type.clone(),
                depth_h: self.depth_h,
                module_len_x: self.grid_step_x.max(0.25),
                module_wid_y: self.grid_step_y.max(0.25),
                dead_load: self.dead_load_kg_m2,
                live_load: self.live_load_kg_m2,
                profile_family: self.profile_family.clone(),
                auto_design: self.auto_design,
                nodes: rep.nodes.clone(),
                bars: rep.bars.clone(),
            });
        } else {
            self.trigger_parametric_solve();
        }
    }

    /// Vacía el lienzo para que el usuario dibuje su propia estructura o módulos desde cero
    pub fn clear_canvas_blank(&mut self) {
        self.bar_start_node_id = None;
        self.selected_bar_id = None;
        self.selected_node_id = None;
        self.report = Some(TridilosaModelReport {
            status: "DRAWING".to_string(),
            solve_time_ms: 0.0,
            topology_type: "CUSTOM".to_string(),
            span_x: self.span_x,
            span_y: self.span_y,
            depth_h: self.depth_h,
            modules_x: self.modules_x,
            modules_y: self.modules_y,
            num_layers: 1,
            module_len_x: self.grid_step_x,
            module_wid_y: self.grid_step_y,
            diag_len_m: ((0.5 * self.grid_step_x).powi(2)
                + (0.5 * self.grid_step_y).powi(2)
                + self.depth_h.powi(2))
            .sqrt(),
            secant_ratio: ((0.5 * self.grid_step_x).powi(2)
                + (0.5 * self.grid_step_y).powi(2)
                + self.depth_h.powi(2))
            .sqrt()
                / self.depth_h.max(0.1),
            secant_ok: true,
            max_deflection_mm: 0.0,
            allowable_deflection_mm: 25.0,
            deflection_ok: true,
            composite_inertia_cm4: 0.0,
            net_steel_weight_kg: 0.0,
            gross_steel_weight_kg: 0.0,
            steel_kg_m2: 0.0,
            concrete_volume_m3: 0.0,
            num_plates: 0,
            plates_weight_kg: 0.0,
            nodes: Vec::new(),
            bars: Vec::new(),
        });
        self.status_msg =
            "Lienzo en blanco listo. Haz clic en la rejilla 3D para dibujar Nodos, Líneas o Módulos (Piñas)."
                .to_string();
    }

    /// Elevación Z activa del plano de trabajo para dibujo de nodos y líneas
    pub fn active_z_elevation(&self) -> f64 {
        match self.workplane_z {
            WorkplaneZ::TopChord => self.depth_h,
            WorkplaneZ::BottomChord => 0.0,
            WorkplaneZ::MidLayer => self.depth_h * 0.5,
            WorkplaneZ::Custom => self.custom_z_m,
        }
    }

    /// Agrega o reutiliza un nodo en (x, y, z) con tolerancia geométrica de 2 cm
    pub fn find_or_insert_node(
        &mut self,
        x: f64,
        y: f64,
        z: f64,
        is_support: bool,
        load_z_kg: f64,
    ) -> usize {
        if let Some(rep) = &mut self.report {
            for (idx, n) in rep.nodes.iter().enumerate() {
                let dist = ((n.x - x).powi(2) + (n.y - y).powi(2) + (n.z - z).powi(2)).sqrt();
                if dist < 0.025 {
                    return idx + 1;
                }
            }
            let new_id = rep.nodes.len() + 1;
            let layer = if (z - self.depth_h).abs() < 0.05 {
                "TOP".to_string()
            } else if z.abs() < 0.05 {
                "BOTTOM".to_string()
            } else {
                "MID".to_string()
            };
            rep.nodes.push(NodeData {
                id: new_id,
                x,
                y,
                z,
                layer,
                is_support,
                load_z_kg,
                ux_mm: 0.0,
                uy_mm: 0.0,
                uz_mm: 0.0,
                rz_kg: 0.0,
            });
            return new_id;
        }
        1
    }

    /// Detecta automáticamente el rol estructural de una barra a partir de sus coordenadas 3D
    pub fn infer_bar_role(&self, ni: &NodeData, nj: &NodeData) -> String {
        if self.new_bar_role != "AUTO" {
            return self.new_bar_role.clone();
        }
        let dx = (nj.x - ni.x).abs();
        let dy = (nj.y - ni.y).abs();
        let dz = (nj.z - ni.z).abs();
        if dz > 0.05 {
            if dx < 0.05 && dy < 0.05 {
                "v".to_string() // Atiesador vertical
            } else {
                "d".to_string() // Diagonal espacial (piña)
            }
        } else if ni.z >= self.depth_h * 0.6 {
            if dx >= dy {
                "cs".to_string()
            } else {
                "ts".to_string()
            }
        } else if dx >= dy {
            "ci".to_string()
        } else {
            "ti".to_string()
        }
    }

    /// Inserta una barra entre `node_i` y `node_j` si no existe duplicada
    pub fn find_or_insert_bar(
        &mut self,
        node_i: usize,
        node_j: usize,
        role_override: Option<&str>,
    ) -> Option<usize> {
        if node_i == node_j {
            return None;
        }
        if let Some(rep) = &mut self.report {
            if node_i == 0
                || node_j == 0
                || node_i > rep.nodes.len()
                || node_j > rep.nodes.len()
            {
                return None;
            }
            for b in &rep.bars {
                if (b.node_i == node_i && b.node_j == node_j)
                    || (b.node_i == node_j && b.node_j == node_i)
                {
                    return Some(b.id);
                }
            }
            let ni = rep.nodes[node_i - 1].clone();
            let nj = rep.nodes[node_j - 1].clone();
            let role = match role_override {
                Some(r) => r.to_string(),
                None => {
                    let dx = (nj.x - ni.x).abs();
                    let dy = (nj.y - ni.y).abs();
                    let dz = (nj.z - ni.z).abs();
                    if dz > 0.05 {
                        if dx < 0.05 && dy < 0.05 {
                            "v".to_string()
                        } else {
                            "d".to_string()
                        }
                    } else if ni.z >= self.depth_h * 0.6 {
                        if dx >= dy {
                            "cs".to_string()
                        } else {
                            "ts".to_string()
                        }
                    } else if dx >= dy {
                        "ci".to_string()
                    } else {
                        "ti".to_string()
                    }
                }
            };
            let L_cm =
                ((nj.x - ni.x).powi(2) + (nj.y - ni.y).powi(2) + (nj.z - ni.z).powi(2)).sqrt()
                    * 100.0;
            let mx = ((0.5 * (ni.x + nj.x)) / self.grid_step_x.max(0.25))
                .floor()
                .max(0.0) as usize
                + 1;
            let my = ((0.5 * (ni.y + nj.y)) / self.grid_step_y.max(0.25))
                .floor()
                .max(0.0) as usize
                + 1;
            let new_id = rep.bars.len() + 1;
            rep.bars.push(BarData {
                id: new_id,
                node_i,
                node_j,
                role,
                module_x: mx,
                module_y: my,
                length_cm: L_cm,
                real_cut_cm: L_cm * 0.94,
                plate_trace_cm: 3.5,
                axial_fem_kg: 0.0,
                axial_hcm_kg: 0.0,
                state: "ZERO".to_string(),
                profile: "1\" x 1/8\"".to_string(),
                area_cm2: 1.48,
                weight_kg: 1.19 * (L_cm / 100.0),
                kl_r: L_cm / 0.49,
                capacity_kg: 2246.0,
                dc_ratio: 0.0,
                passes: true,
            });
            return Some(new_id);
        }
        None
    }

    /// Estampa un módulo piramidal 3D completo de Tridilosa (Piña) en la celda de esquina (x0, y0)
    /// y lo enlaza automáticamente con los módulos vecinos existentes.
    pub fn stamp_3d_module_at(&mut self, x0: f64, y0: f64) {
        let ax = self.grid_step_x.max(0.25);
        let ay = self.grid_step_y.max(0.25);
        let h = self.depth_h.max(0.15);
        let q_node = -0.25 * (self.dead_load_kg_m2 + self.live_load_kg_m2) * (ax * ay);

        // 4 Nodos del marco superior (Z = h)
        let n_tl = self.find_or_insert_node(x0, y0, h, false, q_node);
        let n_tr = self.find_or_insert_node(x0 + ax, y0, h, false, q_node);
        let n_br = self.find_or_insert_node(x0 + ax, y0 + ay, h, false, q_node);
        let n_bl = self.find_or_insert_node(x0, y0 + ay, h, false, q_node);

        // 4 Barras del cordón superior (cs y ts)
        self.find_or_insert_bar(n_tl, n_tr, Some("cs"));
        self.find_or_insert_bar(n_bl, n_br, Some("cs"));
        self.find_or_insert_bar(n_tl, n_bl, Some("ts"));
        self.find_or_insert_bar(n_tr, n_br, Some("ts"));

        // Nodo vértice inferior de la pirámide invertida (Z = 0)
        let cx = x0 + 0.5 * ax;
        let cy = y0 + 0.5 * ay;
        let n_apex = self.find_or_insert_node(cx, cy, 0.0, false, 0.0);

        // 4 Diagonales espaciales de la piña (d)
        self.find_or_insert_bar(n_tl, n_apex, Some("d"));
        self.find_or_insert_bar(n_tr, n_apex, Some("d"));
        self.find_or_insert_bar(n_br, n_apex, Some("d"));
        self.find_or_insert_bar(n_bl, n_apex, Some("d"));

        // Conectar automáticamente el vértice inferior con los vértices inferiores vecinos existentes
        if let Some(rep) = &self.report {
            let mut neighbor_apices: Vec<(usize, &str)> = Vec::new();
            for n in &rep.nodes {
                if n.id == n_apex || n.z > 0.05 {
                    continue;
                }
                let dx = (n.x - cx).abs();
                let dy = (n.y - cy).abs();
                if (dx - ax).abs() < 0.08 && dy < 0.08 {
                    neighbor_apices.push((n.id, "ci"));
                } else if (dy - ay).abs() < 0.08 && dx < 0.08 {
                    neighbor_apices.push((n.id, "ti"));
                }
            }
            for (nb_id, role) in neighbor_apices {
                self.find_or_insert_bar(n_apex, nb_id, Some(role));
            }
        }

        self.trigger_custom_solve();
    }

    /// Elimina el módulo piramidal 3D cuyo vértice inferior está en la celda (x0, y0)
    pub fn erase_3d_module_at(&mut self, x0: f64, y0: f64) {
        let ax = self.grid_step_x.max(0.25);
        let ay = self.grid_step_y.max(0.25);
        let cx = x0 + 0.5 * ax;
        let cy = y0 + 0.5 * ay;

        let mut apex_id_opt = None;
        if let Some(rep) = &self.report {
            for n in &rep.nodes {
                if n.z.abs() < 0.05 && (n.x - cx).abs() < 0.15 && (n.y - cy).abs() < 0.15 {
                    apex_id_opt = Some(n.id);
                    break;
                }
            }
        }
        if let Some(apex_id) = apex_id_opt {
            self.delete_node_by_id(apex_id);
        }
    }

    /// Elimina una barra por su ID y recalcula automáticamente
    pub fn delete_bar_by_id(&mut self, bar_id: usize) {
        if let Some(rep) = &mut self.report {
            rep.bars.retain(|b| b.id != bar_id);
            if self.selected_bar_id == Some(bar_id) {
                self.selected_bar_id = None;
            }
        }
        self.trigger_custom_solve();
    }

    /// Elimina un nodo por su ID, remueve las barras conectadas a él, actualiza índices y recalcula
    pub fn delete_node_by_id(&mut self, node_id: usize) {
        if let Some(rep) = &mut self.report {
            if node_id == 0 || node_id > rep.nodes.len() {
                return;
            }
            rep.bars
                .retain(|b| b.node_i != node_id && b.node_j != node_id);
            rep.nodes.remove(node_id - 1);
            for b in &mut rep.bars {
                if b.node_i > node_id {
                    b.node_i -= 1;
                }
                if b.node_j > node_id {
                    b.node_j -= 1;
                }
            }
            if self.selected_node_id == Some(node_id) {
                self.selected_node_id = None;
            }
            if self.bar_start_node_id == Some(node_id) {
                self.bar_start_node_id = None;
            }
        }
        self.trigger_custom_solve();
    }

    /// Proyección 3D a pantalla 2D centrada en el modelo
    fn project_point(
        &self,
        x: f64,
        y: f64,
        z: f64,
        cx: f64,
        cy: f64,
        cz: f64,
        rect_center: Pos2,
    ) -> (Pos2, f32) {
        let dx = (x - cx) as f32;
        let dy = (y - cy) as f32;
        let dz = (z - cz) as f32;

        // Rotación Yaw alrededor de Z
        let cos_y = self.yaw_rad.cos();
        let sin_y = self.yaw_rad.sin();
        let rx = dx * cos_y - dy * sin_y;
        let ry = dx * sin_y + dy * cos_y;
        let rz = dz;

        // Rotación Pitch alrededor de X de cámara
        let cos_p = self.pitch_rad.cos();
        let sin_p = self.pitch_rad.sin();
        let screen_x = rx;
        let screen_y = -rz * cos_p + ry * sin_p;
        let depth = ry * cos_p + rz * sin_p;

        let pos = Pos2::new(
            rect_center.x + self.pan_offset.x + screen_x * self.zoom,
            rect_center.y + self.pan_offset.y + screen_y * self.zoom,
        );
        (pos, depth)
    }

    /// Inversa exacta de `project_point` sobre el plano horizontal de elevación `z_plane`
    fn unproject_to_z_plane(
        &self,
        screen_pos: Pos2,
        z_plane: f64,
        cx: f64,
        cy: f64,
        cz: f64,
        rect_center: Pos2,
    ) -> (f64, f64, f64) {
        let screen_x = (screen_pos.x - rect_center.x - self.pan_offset.x) / self.zoom.max(1.0);
        let screen_y = (screen_pos.y - rect_center.y - self.pan_offset.y) / self.zoom.max(1.0);

        let rz = (z_plane - cz) as f32;
        let cos_p = self.pitch_rad.cos();
        let sin_p = self.pitch_rad.sin();
        let safe_sin_p = if sin_p.abs() < 0.08 {
            if sin_p >= 0.0 {
                0.08
            } else {
                -0.08
            }
        } else {
            sin_p
        };

        let rx = screen_x;
        let ry = (screen_y + rz * cos_p) / safe_sin_p;

        let cos_y = self.yaw_rad.cos();
        let sin_y = self.yaw_rad.sin();
        let dx = rx * cos_y + ry * sin_y;
        let dy = -rx * sin_y + ry * cos_y;

        let mut x = cx + dx as f64;
        let mut y = cy + dy as f64;

        if self.snap_to_grid {
            let sx = (self.grid_step_x * 0.5).max(0.125);
            let sy = (self.grid_step_y * 0.5).max(0.125);
            x = (x / sx).round() * sx;
            y = (y / sy).round() * sy;
        } else {
            x = (x * 100.0).round() / 100.0;
            y = (y * 100.0).round() / 100.0;
        }

        (x, y, z_plane)
    }

    fn dist_point_to_segment(p: Pos2, a: Pos2, b: Pos2) -> f32 {
        let ab = b - a;
        let ap = p - a;
        let len_sq = ab.length_sq();
        if len_sq < 1e-4 {
            return ap.length();
        }
        let t = (ap.dot(ab) / len_sq).clamp(0.0, 1.0);
        let proj = a + ab * t;
        (p - proj).length()
    }
}

impl eframe::App for TfemApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.first_frame {
            self.first_frame = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }

        // Recibir instantáneamente resultados del servidor persistente de Julia
        while let Ok(resp) = self.solver_rx.try_recv() {
            self.is_solving = false;
            match resp.report {
                Ok(rep) => {
                    self.status_msg = format!(
                        "⚡ Auto-Cálculo Julia ({:.1} ms) | Nodos: {} | Barras: {} | Flecha máx: {:.2} mm | Acero: {:.2} kg/m²",
                        rep.solve_time_ms,
                        rep.nodes.len(),
                        rep.bars.len(),
                        rep.max_deflection_mm,
                        rep.steel_kg_m2
                    );
                    self.report = Some(rep);
                }
                Err(e) => {
                    self.status_msg = e;
                }
            }
        }

        if self.is_solving {
            ctx.request_repaint();
        }

        // Atajos de teclado (Supr / Backspace para eliminar barra o nodo seleccionado, Esc para cancelar línea)
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.bar_start_node_id = None;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace))
            && !ctx.wants_keyboard_input()
        {
            if let Some(nid) = self.selected_node_id {
                self.delete_node_by_id(nid);
            } else if let Some(bid) = self.selected_bar_id {
                self.delete_bar_by_id(bid);
            }
        }

        // Configurar tema oscuro profesional estilo ETABS / CAD
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = Color32::from_rgb(20, 23, 29);
        visuals.window_fill = Color32::from_rgb(16, 18, 24);
        ctx.set_visuals(visuals);

        // ====================================================================
        // 1. BARRA SUPERIOR (HERRAMIENTAS DE DIBUJO CAD 3D, PRESETS Y VISTAS)
        // ====================================================================
        egui::TopBottomPanel::top("top_toolbar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.heading(
                    egui::RichText::new("TFEM // CAD 3D TRIDILOSA")
                        .strong()
                        .color(Color32::from_rgb(80, 200, 255)),
                );
                ui.separator();

                // Herramientas de Dibujo Interactivo
                ui.label(egui::RichText::new("Dibujo 3D:").strong());
                if ui
                    .selectable_label(
                        self.active_tool == DrawTool::SelectOrbit,
                        "🖱 Seleccionar / Orbitar",
                    )
                    .clicked()
                {
                    self.active_tool = DrawTool::SelectOrbit;
                    self.bar_start_node_id = None;
                }
                if ui
                    .selectable_label(self.active_tool == DrawTool::DrawNode, "📍 + Nodo")
                    .clicked()
                {
                    self.active_tool = DrawTool::DrawNode;
                    self.bar_start_node_id = None;
                }
                if ui
                    .selectable_label(
                        self.active_tool == DrawTool::DrawBar,
                        "📏 + Línea (Barra)",
                    )
                    .clicked()
                {
                    self.active_tool = DrawTool::DrawBar;
                    self.bar_start_node_id = None;
                }
                if ui
                    .selectable_label(
                        self.active_tool == DrawTool::DrawModule,
                        "🔺 + Módulo (Piña 3D)",
                    )
                    .clicked()
                {
                    self.active_tool = DrawTool::DrawModule;
                    self.bar_start_node_id = None;
                }
                if ui
                    .selectable_label(
                        self.active_tool == DrawTool::ToggleSupport,
                        "📐 Apoyo (Clic Nodo)",
                    )
                    .clicked()
                {
                    self.active_tool = DrawTool::ToggleSupport;
                    self.bar_start_node_id = None;
                }
                if ui
                    .selectable_label(
                        self.active_tool == DrawTool::AssignLoad,
                        "⬇ Carga (Clic Nodo)",
                    )
                    .clicked()
                {
                    self.active_tool = DrawTool::AssignLoad;
                    self.bar_start_node_id = None;
                }

                if ui
                    .button(
                        egui::RichText::new("🗑 Lienzo en Blanco")
                            .color(Color32::from_rgb(255, 130, 110)),
                    )
                    .clicked()
                {
                    self.clear_canvas_blank();
                }

                ui.separator();
                ui.label("Plano Z:");
                egui::ComboBox::from_id_salt("workplane_z_combo")
                    .selected_text(match self.workplane_z {
                        WorkplaneZ::TopChord => format!("Superior (Z={:.2}m)", self.depth_h),
                        WorkplaneZ::BottomChord => "Inferior (Z=0.00m)".to_string(),
                        WorkplaneZ::MidLayer => format!("Medio (Z={:.2}m)", self.depth_h * 0.5),
                        WorkplaneZ::Custom => format!("Libre (Z={:.2}m)", self.custom_z_m),
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.workplane_z,
                            WorkplaneZ::TopChord,
                            "Cordón Superior (Z = H)",
                        );
                        ui.selectable_value(
                            &mut self.workplane_z,
                            WorkplaneZ::BottomChord,
                            "Cordón Inferior (Z = 0)",
                        );
                        ui.selectable_value(
                            &mut self.workplane_z,
                            WorkplaneZ::MidLayer,
                            "Plano Intermedio (Z = H/2)",
                        );
                        ui.selectable_value(
                            &mut self.workplane_z,
                            WorkplaneZ::Custom,
                            "Elevación Z Personalizada",
                        );
                    });

                ui.checkbox(&mut self.snap_to_grid, " Imán Rejilla");
                ui.checkbox(&mut self.show_work_grid, "Ver Rejilla");

                ui.separator();
                if ui.button("Iso 3D").clicked() {
                    self.yaw_rad = -0.65;
                    self.pitch_rad = 0.48;
                    self.pan_offset = Vec2::ZERO;
                }
                if ui.button("Planta XY").clicked() {
                    self.yaw_rad = 0.0;
                    self.pitch_rad = 1.50;
                    self.pan_offset = Vec2::ZERO;
                }
                if ui.button("Alzado XZ").clicked() {
                    self.yaw_rad = 0.0;
                    self.pitch_rad = 0.12;
                    self.pan_offset = Vec2::ZERO;
                }
            });
        });

        // ====================================================================
        // 2. BARRA DE ESTADO INFERIOR
        // ====================================================================
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let status_col = if self.is_solving {
                    Color32::from_rgb(255, 210, 80)
                } else {
                    Color32::from_rgb(90, 230, 130)
                };
                ui.colored_label(status_col, "●");
                ui.label(&self.status_msg);
                if let Some((sx, sy, sz)) = self.snapped_3d_cursor {
                    ui.separator();
                    ui.colored_label(
                        Color32::from_rgb(120, 220, 255),
                        format!("Cursor 3D: X={:.2}m, Y={:.2}m, Z={:.2}m", sx, sy, sz),
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label("Cálculo Automático Instantáneo | Clic Der. Arrastrar: Pan | Rueda: Zoom");
                });
            });
        });

        // ====================================================================
        // 3. PANEL INFERIOR DE TABLAS DE INGENIERÍA
        // ====================================================================
        egui::TopBottomPanel::bottom("engineering_tables_panel")
            .resizable(true)
            .default_height(195.0)
            .min_height(120.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut self.bottom_tab,
                        BottomTab::HcmVsFem,
                        "📊 1. Comparativa Axial: Heberto Castillo (HCM) vs. Matriz Rigidez 3D + Diseño AISC",
                    );
                    ui.selectable_value(
                        &mut self.bottom_tab,
                        BottomTab::WorkshopCuts,
                        "📐 2. Despiece de Taller: Longitud Real de Corte y Traza en Placa (Cuaderno 5)",
                    );
                    ui.selectable_value(
                        &mut self.bottom_tab,
                        BottomTab::QuantificationBom,
                        "📦 3. Cuantificación de Obra (Acero, Placas, Concreto e Inercia Steiner)",
                    );
                });
                ui.separator();

                if let Some(rep) = &self.report {
                    let bars_snapshot = rep.bars.clone();
                    let mut bar_to_delete: Option<usize> = None;

                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| match self.bottom_tab {
                            BottomTab::HcmVsFem => {
                                egui::Grid::new("grid_hcm_fem")
                                    .striped(true)
                                    .min_col_width(68.0)
                                    .show(ui, |ui| {
                                        ui.strong("ID Barra");
                                        ui.strong("Nodos (i->j)");
                                        ui.strong("Rol");
                                        ui.strong("Estado");
                                        ui.strong("F. Axial 3D (kg)");
                                        ui.strong("F. Método HCM (kg)");
                                        ui.strong("Perfil AISC");
                                        ui.strong("KL / r");
                                        ui.strong("Capacidad (kg)");
                                        ui.strong("Ratio D/C");
                                        ui.strong("Acción");
                                        ui.end_row();

                                        for b in bars_snapshot.iter().take(150) {
                                            let is_sel = self.selected_bar_id == Some(b.id);
                                            if ui
                                                .selectable_label(is_sel, format!("#{}", b.id))
                                                .clicked()
                                            {
                                                self.selected_bar_id = Some(b.id);
                                                self.selected_node_id = None;
                                            }
                                            ui.label(format!("{} -> {}", b.node_i, b.node_j));
                                            ui.label(match b.role.as_str() {
                                                "d" => "Diagonal (d)",
                                                "cs" => "C. Sup. X (cs)",
                                                "ts" => "C. Sup. Y (ts)",
                                                "ci" => "C. Inf. X (ci)",
                                                "ti" => "C. Inf. Y (ti)",
                                                "v" => "Vertical (v)",
                                                _ => &b.role,
                                            });
                                            let state_col = match b.state.as_str() {
                                                "COMPRESSION" => Color32::from_rgb(255, 100, 100),
                                                "TENSION" => Color32::from_rgb(90, 190, 255),
                                                _ => Color32::GRAY,
                                            };
                                            ui.colored_label(state_col, &b.state);
                                            ui.label(format!("{:.1}", b.axial_fem_kg));
                                            ui.label(format!("{:.1}", b.axial_hcm_kg));
                                            ui.label(&b.profile);
                                            ui.label(format!("{:.1}", b.kl_r));
                                            ui.label(format!("{:.1}", b.capacity_kg));
                                            let dc_col = if b.passes {
                                                Color32::from_rgb(90, 230, 120)
                                            } else {
                                                Color32::from_rgb(255, 70, 70)
                                            };
                                            ui.colored_label(
                                                dc_col,
                                                format!(
                                                    "{:.2} {}",
                                                    b.dc_ratio,
                                                    if b.passes { "OK" } else { "FALLA" }
                                                ),
                                            );
                                            if ui.small_button("🗑").clicked() {
                                                bar_to_delete = Some(b.id);
                                            }
                                            ui.end_row();
                                        }
                                    });
                            }
                            BottomTab::WorkshopCuts => {
                                egui::Grid::new("grid_cuts")
                                    .striped(true)
                                    .min_col_width(85.0)
                                    .show(ui, |ui| {
                                        ui.strong("ID Barra");
                                        ui.strong("Rol");
                                        ui.strong("Perfil Comercial");
                                        ui.strong("Long. Eje a Eje (cm)");
                                        ui.strong("Corte Real Taller (cm)");
                                        ui.strong("Descuento Total (cm)");
                                        ui.strong("Traza en Placa (cm)");
                                        ui.strong("Peso Pieza (kg)");
                                        ui.end_row();

                                        for b in bars_snapshot.iter().take(150) {
                                            ui.label(format!("#{}", b.id));
                                            ui.label(&b.role);
                                            ui.label(&b.profile);
                                            ui.label(format!("{:.2} cm", b.length_cm));
                                            ui.colored_label(
                                                Color32::from_rgb(120, 230, 160),
                                                format!("{:.2} cm", b.real_cut_cm),
                                            );
                                            ui.label(format!(
                                                "-{:.2} cm",
                                                (b.length_cm - b.real_cut_cm).max(0.0)
                                            ));
                                            ui.colored_label(
                                                Color32::from_rgb(255, 210, 90),
                                                format!("{:.2} cm", b.plate_trace_cm),
                                            );
                                            ui.label(format!("{:.3} kg", b.weight_kg));
                                            ui.end_row();
                                        }
                                    });
                            }
                            BottomTab::QuantificationBom => {
                                ui.columns(3, |cols| {
                                    cols[0].heading("Acero Estructural (ASTM A-36)");
                                    cols[0].label(format!(
                                        "• Peso Neto de Barras: {:.2} kg",
                                        rep.net_steel_weight_kg - rep.plates_weight_kg
                                    ));
                                    cols[0].label(format!(
                                        "• Nodos con Placa 3/16\": {} placas ({:.2} kg)",
                                        rep.num_plates, rep.plates_weight_kg
                                    ));
                                    cols[0].label(format!(
                                        "• Peso Neto Total Acero: {:.2} kg",
                                        rep.net_steel_weight_kg
                                    ));
                                    cols[0].label(format!(
                                        "• Peso Bruto (+10% Desperdicio): {:.2} kg",
                                        rep.gross_steel_weight_kg
                                    ));
                                    cols[0].colored_label(
                                        Color32::from_rgb(90, 220, 255),
                                        format!(
                                            "• Consumo Unitario: {:.2} kg/m²",
                                            rep.steel_kg_m2
                                        ),
                                    );

                                    cols[1].heading("Capa de Compresión y Geometría");
                                    cols[1].label(format!(
                                        "• Área en Planta: {:.2} m² ({:.2}m x {:.2}m)",
                                        rep.span_x * rep.span_y,
                                        rep.span_x,
                                        rep.span_y
                                    ));
                                    cols[1].label(format!(
                                        "• Volumen Concreto (e=5cm): {:.3} m³",
                                        rep.concrete_volume_m3
                                    ));
                                    cols[1].label(format!(
                                        "• Longitud Teórica Diagonal: {:.3} m",
                                        rep.diag_len_m
                                    ));
                                    cols[1].label(format!(
                                        "• Secante (Ld / H): {:.4} ({})",
                                        rep.secant_ratio,
                                        if rep.secant_ok {
                                            "ÓPTIMO <= 1.50"
                                        } else {
                                            "FUERA DE RANGO"
                                        }
                                    ));

                                    cols[2].heading("Servicio e Inercia (Steiner)");
                                    cols[2].label(format!(
                                        "• Inercia Compuesta Homogeneizada Ix: {:.0} cm⁴",
                                        rep.composite_inertia_cm4
                                    ));
                                    cols[2].label(format!(
                                        "• Flecha Máxima Calculada (MEF 3D): {:.2} mm",
                                        rep.max_deflection_mm
                                    ));
                                    cols[2].label(format!(
                                        "• Flecha Admisible (L/240 + 5mm): {:.2} mm",
                                        rep.allowable_deflection_mm
                                    ));
                                    let def_col = if rep.deflection_ok {
                                        Color32::from_rgb(90, 235, 130)
                                    } else {
                                        Color32::from_rgb(255, 80, 80)
                                    };
                                    cols[2].colored_label(
                                        def_col,
                                        if rep.deflection_ok {
                                            "✔ CUMPLE FLECHA SERVICIO"
                                        } else {
                                            "✘ EXCEDE FLECHA ADMISIBLE"
                                        },
                                    );
                                });
                            }
                        });

                    if let Some(bid) = bar_to_delete {
                        self.delete_bar_by_id(bid);
                    }
                }
            });

        // ====================================================================
        // 4. PANEL IZQUIERDO (DIBUJO CAD 3D, GENERADOR BASE Y CARGAS EN VIVO)
        // ====================================================================
        egui::SidePanel::left("left_controls_panel")
            .resizable(true)
            .default_width(315.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.heading("✏ Opciones de Dibujo 3D");
                    ui.separator();

                    egui::Grid::new("cad_draw_grid")
                        .num_columns(2)
                        .spacing([10.0, 6.0])
                        .show(ui, |ui| {
                            ui.label("Paso Rejilla ΔX (m):");
                            ui.add(
                                egui::DragValue::new(&mut self.grid_step_x)
                                    .speed(0.05)
                                    .range(0.25..=5.0),
                            );
                            ui.end_row();

                            ui.label("Paso Rejilla ΔY (m):");
                            ui.add(
                                egui::DragValue::new(&mut self.grid_step_y)
                                    .speed(0.05)
                                    .range(0.25..=5.0),
                            );
                            ui.end_row();

                            ui.label("Peralte H (m):");
                            if ui
                                .add(
                                    egui::DragValue::new(&mut self.depth_h)
                                        .speed(0.02)
                                        .range(0.20..=4.0),
                                )
                                .changed()
                            {
                                self.trigger_custom_solve();
                            }
                            ui.end_row();

                            if self.workplane_z == WorkplaneZ::Custom {
                                ui.label("Elevación Z (m):");
                                ui.add(
                                    egui::DragValue::new(&mut self.custom_z_m)
                                        .speed(0.05)
                                        .range(-5.0..=10.0),
                                );
                                ui.end_row();
                            }

                            ui.label("Rol Nueva Barra:");
                            egui::ComboBox::from_id_salt("new_bar_role_cb")
                                .selected_text(match self.new_bar_role.as_str() {
                                    "AUTO" => "Auto-detectar por 3D",
                                    "d" => "Diagonal (d)",
                                    "cs" => "Cordón Sup. X (cs)",
                                    "ts" => "Cordón Sup. Y (ts)",
                                    "ci" => "Cordón Inf. X (ci)",
                                    "ti" => "Cordón Inf. Y (ti)",
                                    "v" => "Vertical (v)",
                                    _ => "Auto",
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut self.new_bar_role,
                                        "AUTO".to_string(),
                                        "Auto-detectar por 3D",
                                    );
                                    ui.selectable_value(
                                        &mut self.new_bar_role,
                                        "d".to_string(),
                                        "Diagonal Espacial (d)",
                                    );
                                    ui.selectable_value(
                                        &mut self.new_bar_role,
                                        "cs".to_string(),
                                        "Cordón Sup. Long. (cs)",
                                    );
                                    ui.selectable_value(
                                        &mut self.new_bar_role,
                                        "ts".to_string(),
                                        "Cordón Sup. Transv. (ts)",
                                    );
                                    ui.selectable_value(
                                        &mut self.new_bar_role,
                                        "ci".to_string(),
                                        "Cordón Inf. Long. (ci)",
                                    );
                                    ui.selectable_value(
                                        &mut self.new_bar_role,
                                        "ti".to_string(),
                                        "Cordón Inf. Transv. (ti)",
                                    );
                                    ui.selectable_value(
                                        &mut self.new_bar_role,
                                        "v".to_string(),
                                        "Atiesador Vertical (v)",
                                    );
                                });
                            ui.end_row();

                            ui.label("Carga Puntual Pz (kg):");
                            ui.add(
                                egui::DragValue::new(&mut self.new_node_load_z_kg)
                                    .speed(10.0)
                                    .range(-20000.0..=20000.0),
                            );
                            ui.end_row();
                        });

                    ui.checkbox(
                        &mut self.new_node_is_support,
                        "Crear nuevos nodos como Apoyo Fijo",
                    );

                    // Inserción rápida de Nodo por coordenadas exactas (X, Y, Z)
                    ui.collapsing("➕ Insertar Nodo por Coordenada Exacta", |ui| {
                        ui.horizontal(|ui| {
                            ui.label("X:");
                            ui.add(egui::DragValue::new(&mut self.manual_node_x).speed(0.1));
                            ui.label("Y:");
                            ui.add(egui::DragValue::new(&mut self.manual_node_y).speed(0.1));
                            ui.label("Z:");
                            ui.add(egui::DragValue::new(&mut self.manual_node_z).speed(0.1));
                        });
                        if ui.button("📍 Agregar Nodo (X, Y, Z)").clicked() {
                            let nid = self.find_or_insert_node(
                                self.manual_node_x,
                                self.manual_node_y,
                                self.manual_node_z,
                                self.new_node_is_support,
                                self.new_node_load_z_kg,
                            );
                            self.selected_node_id = Some(nid);
                            self.trigger_custom_solve();
                        }
                    });

                    ui.add_space(10.0);
                    ui.heading("⚡ Cargas y Perfiles (Auto-Cálculo)");
                    ui.separator();

                    let mut custom_changed = false;
                    egui::Grid::new("loads_profiles_grid")
                        .num_columns(2)
                        .spacing([10.0, 6.0])
                        .show(ui, |ui| {
                            ui.label("Carga Muerta (kg/m²):");
                            if ui
                                .add(
                                    egui::DragValue::new(&mut self.dead_load_kg_m2)
                                        .speed(5.0)
                                        .range(10.0..=2000.0),
                                )
                                .changed()
                            {
                                custom_changed = true;
                            }
                            ui.end_row();

                            ui.label("Carga Viva (kg/m²):");
                            if ui
                                .add(
                                    egui::DragValue::new(&mut self.live_load_kg_m2)
                                        .speed(5.0)
                                        .range(10.0..=2000.0),
                                )
                                .changed()
                            {
                                custom_changed = true;
                            }
                            ui.end_row();

                            ui.label("Catálogo de Acero:");
                            let prev_fam = self.profile_family.clone();
                            egui::ComboBox::from_id_salt("prof_family")
                                .selected_text(match self.profile_family.as_str() {
                                    "ANGLE" => "Ángulos L (A-36)",
                                    "PTR" => "PTR Cuadrado",
                                    "REBAR" => "Varilla AR-42",
                                    _ => &self.profile_family,
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut self.profile_family,
                                        "ANGLE".to_string(),
                                        "Ángulos L (ASTM A-36)",
                                    );
                                    ui.selectable_value(
                                        &mut self.profile_family,
                                        "PTR".to_string(),
                                        "PTR Cuadrado (1V/2V)",
                                    );
                                    ui.selectable_value(
                                        &mut self.profile_family,
                                        "REBAR".to_string(),
                                        "Varilla Corrugada AR-42",
                                    );
                                });
                            if self.profile_family != prev_fam {
                                custom_changed = true;
                            }
                            ui.end_row();
                        });

                    if ui
                        .checkbox(
                            &mut self.auto_design,
                            "Optimización Automática de Perfiles AISC",
                        )
                        .changed()
                    {
                        custom_changed = true;
                    }

                    if custom_changed {
                        self.trigger_custom_solve();
                    }

                    ui.add_space(10.0);
                    ui.collapsing("🏗 Generador Paramétrico de Malla Base", |ui| {
                        let mut param_changed = false;
                        egui::Grid::new("param_grid")
                            .num_columns(2)
                            .spacing([10.0, 6.0])
                            .show(ui, |ui| {
                                ui.label("Geometría Base:");
                                let prev_topo = self.topology_type.clone();
                                egui::ComboBox::from_id_salt("topo_combo")
                                    .selected_text(&self.topology_type)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut self.topology_type,
                                            "V".to_string(),
                                            "V — Losa Bidireccional",
                                        );
                                        ui.selectable_value(
                                            &mut self.topology_type,
                                            "W".to_string(),
                                            "W — Triditrabe",
                                        );
                                        ui.selectable_value(
                                            &mut self.topology_type,
                                            "X".to_string(),
                                            "X — Doble Lecho",
                                        );
                                    });
                                if self.topology_type != prev_topo {
                                    param_changed = true;
                                }
                                ui.end_row();

                                ui.label("Claro Lx (m):");
                                if ui
                                    .add(
                                        egui::DragValue::new(&mut self.span_x)
                                            .speed(0.25)
                                            .range(2.0..=60.0),
                                    )
                                    .changed()
                                {
                                    param_changed = true;
                                }
                                ui.end_row();

                                ui.label("Claro Ly (m):");
                                if ui
                                    .add(
                                        egui::DragValue::new(&mut self.span_y)
                                            .speed(0.25)
                                            .range(1.0..=40.0),
                                    )
                                    .changed()
                                {
                                    param_changed = true;
                                }
                                ui.end_row();

                                ui.label("Módulos Nx:");
                                if ui
                                    .add(
                                        egui::DragValue::new(&mut self.modules_x)
                                            .speed(1)
                                            .range(2..=30),
                                    )
                                    .changed()
                                {
                                    param_changed = true;
                                }
                                ui.end_row();

                                ui.label("Módulos Ny:");
                                if ui
                                    .add(
                                        egui::DragValue::new(&mut self.modules_y)
                                            .speed(1)
                                            .range(1..=20),
                                    )
                                    .changed()
                                {
                                    param_changed = true;
                                }
                                ui.end_row();

                                ui.label("Apoyos:");
                                let prev_sup = self.support_mode.clone();
                                egui::ComboBox::from_id_salt("supp_combo")
                                    .selected_text(&self.support_mode)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut self.support_mode,
                                            "ENDS_X".to_string(),
                                            "Extremos X",
                                        );
                                        ui.selectable_value(
                                            &mut self.support_mode,
                                            "PERIMETER".to_string(),
                                            "Perimetral 4 Lados",
                                        );
                                        ui.selectable_value(
                                            &mut self.support_mode,
                                            "FOUR_CORNERS".to_string(),
                                            "4 Columnas Esquina",
                                        );
                                        ui.selectable_value(
                                            &mut self.support_mode,
                                            "CANTILEVER_X".to_string(),
                                            "Cantiléver",
                                        );
                                    });
                                if self.support_mode != prev_sup {
                                    param_changed = true;
                                }
                                ui.end_row();
                            });

                        if param_changed {
                            self.trigger_parametric_solve();
                        }

                        ui.horizontal(|ui| {
                            if ui.small_button("Ej. Triditrabe W (10m)").clicked() {
                                self.topology_type = "W".to_string();
                                self.span_x = 10.0;
                                self.span_y = 2.0;
                                self.depth_h = 0.70;
                                self.modules_x = 10;
                                self.modules_y = 2;
                                self.support_mode = "ENDS_X".to_string();
                                self.trigger_parametric_solve();
                            }
                            if ui.small_button("Ej. Puente 18m").clicked() {
                                self.topology_type = "V".to_string();
                                self.span_x = 18.0;
                                self.span_y = 3.0;
                                self.depth_h = 1.00;
                                self.modules_x = 12;
                                self.modules_y = 2;
                                self.support_mode = "ENDS_X".to_string();
                                self.trigger_parametric_solve();
                            }
                        });
                    });

                    ui.add_space(10.0);
                    ui.heading("🎨 Visualización y Capas 3D");
                    ui.separator();

                    ui.radio_value(
                        &mut self.color_mode,
                        ColorMode::ByRole,
                        "Por Rol (C.Sup, C.Inf, Diag.)",
                    );
                    ui.radio_value(
                        &mut self.color_mode,
                        ColorMode::ByStressState,
                        "Por Esfuerzo (Rojo=Comp, Azul=Tens)",
                    );
                    ui.radio_value(
                        &mut self.color_mode,
                        ColorMode::ByTrafficLightDC,
                        "Semáforo AISC (Ratio D/C)",
                    );

                    ui.checkbox(&mut self.show_deformed, "Mostrar Deformada Elástica 3D");
                    if self.show_deformed {
                        ui.add(
                            egui::Slider::new(&mut self.deform_scale, 1.0..=150.0)
                                .text("Escala Def."),
                        );
                    }

                    ui.checkbox(&mut self.show_nodes, "Nodos (Placas)");
                    ui.checkbox(&mut self.show_supports, "Apoyos (Triángulos)");
                    ui.checkbox(&mut self.show_top_chord, "Cordón Superior (cs, ts)");
                    ui.checkbox(&mut self.show_bottom_chord, "Cordón Inferior (ci, ti)");
                    ui.checkbox(&mut self.show_diagonals, "Diagonales (d)");
                    ui.checkbox(&mut self.show_concrete_slab, "Dovela Concreto");
                });
            });

        // ====================================================================
        // 5. PANEL DERECHO (INSPECTOR Y EDITOR EN VIVO DE NODO O BARRA)
        // ====================================================================
        egui::SidePanel::right("right_inspector_panel")
            .resizable(true)
            .default_width(305.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.heading("🔍 Inspector / Editor en Vivo");
                    ui.separator();

                    // Editor de Nodo Seleccionado
                    let mut node_modified = false;
                    let mut node_to_delete: Option<usize> = None;
                    let active_nid = self.hovered_node_id.or(self.selected_node_id);

                    if let Some(nid) = active_nid {
                        if let Some(rep) = &mut self.report {
                            if nid >= 1 && nid <= rep.nodes.len() {
                                let node = &mut rep.nodes[nid - 1];
                                ui.label(
                                    egui::RichText::new(format!(
                                        "📍 NODO #{} ({})",
                                        node.id, node.layer
                                    ))
                                    .strong()
                                    .color(Color32::from_rgb(110, 230, 150)),
                                );

                                egui::Grid::new("node_editor_grid")
                                    .striped(true)
                                    .show(ui, |ui| {
                                        ui.label("Coordenada X (m):");
                                        if ui
                                            .add(egui::DragValue::new(&mut node.x).speed(0.05))
                                            .changed()
                                        {
                                            node_modified = true;
                                        }
                                        ui.end_row();

                                        ui.label("Coordenada Y (m):");
                                        if ui
                                            .add(egui::DragValue::new(&mut node.y).speed(0.05))
                                            .changed()
                                        {
                                            node_modified = true;
                                        }
                                        ui.end_row();

                                        ui.label("Coordenada Z (m):");
                                        if ui
                                            .add(egui::DragValue::new(&mut node.z).speed(0.05))
                                            .changed()
                                        {
                                            node_modified = true;
                                        }
                                        ui.end_row();

                                        ui.label("Condición Apoyo:");
                                        if ui
                                            .checkbox(&mut node.is_support, "Apoyo Fijo (UX=UY=UZ=0)")
                                            .changed()
                                        {
                                            node_modified = true;
                                        }
                                        ui.end_row();

                                        ui.label("Carga Vertical Pz (kg):");
                                        if ui
                                            .add(egui::DragValue::new(&mut node.load_z_kg).speed(10.0))
                                            .changed()
                                        {
                                            node_modified = true;
                                        }
                                        ui.end_row();

                                        ui.label("Desplazamiento UZ:");
                                        ui.label(format!("{:.3} mm", node.uz_mm));
                                        ui.end_row();

                                        ui.label("Reacción Rz:");
                                        ui.label(format!("{:.2} kg", node.rz_kg));
                                        ui.end_row();
                                    });

                                if ui
                                    .button(
                                        egui::RichText::new("🗑 Eliminar este Nodo")
                                            .color(Color32::from_rgb(255, 110, 110)),
                                    )
                                    .clicked()
                                {
                                    node_to_delete = Some(nid);
                                }
                                ui.separator();
                            }
                        }
                    }

                    if node_modified {
                        self.trigger_custom_solve();
                    }
                    if let Some(nid) = node_to_delete {
                        self.delete_node_by_id(nid);
                    }

                    // Editor e Inspector de Barra Seleccionada
                    let mut bar_modified = false;
                    let mut bar_to_delete: Option<usize> = None;
                    let sel_bid = self.hovered_bar_id.or(self.selected_bar_id);

                    if let Some(bid) = sel_bid {
                        if let Some(rep) = &mut self.report {
                            if let Some(bar) = rep.bars.iter_mut().find(|b| b.id == bid) {
                                ui.label(
                                    egui::RichText::new(format!("📏 BARRA #{}", bar.id))
                                        .strong()
                                        .color(Color32::from_rgb(255, 220, 100)),
                                );

                                egui::Grid::new("inspector_bar_grid")
                                    .striped(true)
                                    .show(ui, |ui| {
                                        ui.label("Nodos (i -> j):");
                                        ui.label(format!("Nodo #{} -> Nodo #{}", bar.node_i, bar.node_j));
                                        ui.end_row();

                                        ui.label("Rol Estructural:");
                                        let prev_role = bar.role.clone();
                                        egui::ComboBox::from_id_salt("edit_bar_role")
                                            .selected_text(&bar.role)
                                            .show_ui(ui, |ui| {
                                                ui.selectable_value(&mut bar.role, "d".to_string(), "d (Diagonal)");
                                                ui.selectable_value(&mut bar.role, "cs".to_string(), "cs (Cordón Sup. X)");
                                                ui.selectable_value(&mut bar.role, "ts".to_string(), "ts (Cordón Sup. Y)");
                                                ui.selectable_value(&mut bar.role, "ci".to_string(), "ci (Cordón Inf. X)");
                                                ui.selectable_value(&mut bar.role, "ti".to_string(), "ti (Cordón Inf. Y)");
                                                ui.selectable_value(&mut bar.role, "v".to_string(), "v (Vertical)");
                                            });
                                        if bar.role != prev_role {
                                            bar_modified = true;
                                        }
                                        ui.end_row();

                                        ui.label("Estado Mecánico:");
                                        let st_col = if bar.state == "COMPRESSION" {
                                            Color32::from_rgb(255, 110, 110)
                                        } else {
                                            Color32::from_rgb(100, 200, 255)
                                        };
                                        ui.colored_label(st_col, &bar.state);
                                        ui.end_row();

                                        ui.label("Axial MEF 3D:");
                                        ui.strong(format!("{:.2} kg", bar.axial_fem_kg));
                                        ui.end_row();

                                        ui.label("Axial Método HCM:");
                                        ui.label(format!("{:.2} kg", bar.axial_hcm_kg));
                                        ui.end_row();

                                        ui.label("Perfil AISC:");
                                        ui.strong(&bar.profile);
                                        ui.end_row();

                                        ui.label("Esbeltez (KL/r):");
                                        ui.label(format!("{:.2}", bar.kl_r));
                                        ui.end_row();

                                        ui.label("Capacidad Admisible:");
                                        ui.label(format!("{:.2} kg", bar.capacity_kg));
                                        ui.end_row();

                                        ui.label("Ratio D/C:");
                                        let pass_col = if bar.passes {
                                            Color32::from_rgb(90, 230, 120)
                                        } else {
                                            Color32::from_rgb(255, 80, 80)
                                        };
                                        ui.colored_label(
                                            pass_col,
                                            format!(
                                                "{:.3} ({})",
                                                bar.dc_ratio,
                                                if bar.passes { "CUMPLE" } else { "FALLA" }
                                            ),
                                        );
                                        ui.end_row();

                                        ui.label("Corte Real Taller:");
                                        ui.label(format!("{:.2} cm (Eje: {:.2} cm)", bar.real_cut_cm, bar.length_cm));
                                        ui.end_row();

                                        ui.label("Traza en Placa:");
                                        ui.label(format!("{:.2} cm", bar.plate_trace_cm));
                                        ui.end_row();
                                    });

                                if ui
                                    .button(
                                        egui::RichText::new("🗑 Eliminar esta Barra")
                                            .color(Color32::from_rgb(255, 110, 110)),
                                    )
                                    .clicked()
                                {
                                    bar_to_delete = Some(bid);
                                }
                            }
                        }
                    }

                    if bar_modified {
                        self.trigger_custom_solve();
                    }
                    if let Some(bid) = bar_to_delete {
                        self.delete_bar_by_id(bid);
                    }
                });
            });

        // ====================================================================
        // 6. VISOR CENTRAL CAD 3D INTERACTIVO (NODOS, LÍNEAS Y MÓDULOS)
        // ====================================================================
        egui::CentralPanel::default().show(ctx, |ui| {
            let (rect, response) =
                ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
            let painter = ui.painter_at(rect);

            // Fondo oscuro estilo espacio de modelado ETABS / CAD
            painter.rect_filled(rect, 0.0, Color32::from_rgb(12, 15, 20));

            // Control de Cámara 3D:
            // - En modo Seleccionar/Orbitar: Arrastrar Clic Izquierdo orbita.
            // - En modos de Dibujo: Arrastrar Rueda Central (o Shift + Clic Izq) orbita; Arrastrar Clic Derecho desplaza (Pan).
            let shift_held = ui.input(|i| i.modifiers.shift);
            if response.dragged_by(egui::PointerButton::Middle)
                || (response.dragged_by(egui::PointerButton::Primary)
                    && (self.active_tool == DrawTool::SelectOrbit || shift_held))
            {
                let delta = response.drag_delta();
                self.yaw_rad += delta.x * 0.008;
                self.pitch_rad = (self.pitch_rad + delta.y * 0.008).clamp(-1.52, 1.52);
            }
            if response.dragged_by(egui::PointerButton::Secondary) {
                self.pan_offset += response.drag_delta();
            }
            if response.hovered() {
                let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                if scroll.abs() > 0.1 {
                    self.zoom = (self.zoom * (1.0 + scroll * 0.0015)).clamp(10.0, 280.0);
                }
            }

            let span_x_ref = self.report.as_ref().map(|r| r.span_x).unwrap_or(self.span_x);
            let span_y_ref = self.report.as_ref().map(|r| r.span_y).unwrap_or(self.span_y);
            let cx = span_x_ref * 0.5;
            let cy = span_y_ref * 0.5;
            let cz = self.depth_h * 0.5;
            let center_2d = rect.center();
            let z_active = self.active_z_elevation();

            // 1. Dibujar Rejilla de Construcción 3D en el plano Z activo
            if self.show_work_grid {
                let gx_step = self.grid_step_x.max(0.25);
                let gy_step = self.grid_step_y.max(0.25);
                let nx_lines = ((span_x_ref / gx_step).ceil() as isize).clamp(4, 30);
                let ny_lines = ((span_y_ref / gy_step).ceil() as isize).clamp(4, 30);

                for i in -2..=(nx_lines + 2) {
                    let x = i as f64 * gx_step;
                    let (p1, _) = self.project_point(
                        x,
                        -2.0 * gy_step,
                        z_active,
                        cx,
                        cy,
                        cz,
                        center_2d,
                    );
                    let (p2, _) = self.project_point(
                        x,
                        (ny_lines + 2) as f64 * gy_step,
                        z_active,
                        cx,
                        cy,
                        cz,
                        center_2d,
                    );
                    let col = if i == 0 {
                        Color32::from_rgba_unmultiplied(120, 70, 70, 90)
                    } else {
                        Color32::from_rgba_unmultiplied(55, 65, 85, 65)
                    };
                    painter.line_segment([p1, p2], Stroke::new(1.0_f32, col));
                }
                for j in -2..=(ny_lines + 2) {
                    let y = j as f64 * gy_step;
                    let (p1, _) = self.project_point(
                        -2.0 * gx_step,
                        y,
                        z_active,
                        cx,
                        cy,
                        cz,
                        center_2d,
                    );
                    let (p2, _) = self.project_point(
                        (nx_lines + 2) as f64 * gx_step,
                        y,
                        z_active,
                        cx,
                        cy,
                        cz,
                        center_2d,
                    );
                    let col = if j == 0 {
                        Color32::from_rgba_unmultiplied(70, 120, 70, 90)
                    } else {
                        Color32::from_rgba_unmultiplied(55, 65, 85, 65)
                    };
                    painter.line_segment([p1, p2], Stroke::new(1.0_f32, col));
                }
            }

            // Acciones diferidas por interacción de clic en el visor 3D
            let mut action_add_node: Option<(f64, f64, f64)> = None;
            let mut action_add_bar: Option<(usize, usize)> = None;
            let mut action_add_bar_to_new_node: Option<(usize, (f64, f64, f64))> = None;
            let mut action_stamp_module: Option<(f64, f64)> = None;
            let mut action_erase_module: Option<(f64, f64)> = None;
            let mut action_toggle_support_node: Option<usize> = None;
            let mut action_assign_load_node: Option<usize> = None;

            if let Some(rep) = &self.report {
                // 2. Contorno alámbrico de la dovela de concreto superior
                if self.show_concrete_slab && !rep.nodes.is_empty() {
                    let h = self.depth_h + 0.03;
                    let (p1, _) = self.project_point(0.0, 0.0, h, cx, cy, cz, center_2d);
                    let (p2, _) = self.project_point(rep.span_x, 0.0, h, cx, cy, cz, center_2d);
                    let (p3, _) =
                        self.project_point(rep.span_x, rep.span_y, h, cx, cy, cz, center_2d);
                    let (p4, _) = self.project_point(0.0, rep.span_y, h, cx, cy, cz, center_2d);

                    painter.add(egui::Shape::convex_polygon(
                        vec![p1, p2, p3, p4],
                        Color32::from_rgba_unmultiplied(120, 160, 190, 14),
                        Stroke::new(
                            1.0_f32,
                            Color32::from_rgba_unmultiplied(140, 180, 210, 55),
                        ),
                    ));
                }

                // 3. Proyectar todos los nodos
                let mut proj_nodes: Vec<(Pos2, f32)> = Vec::with_capacity(rep.nodes.len());
                for n in &rep.nodes {
                    let (dx, dy, dz) = if self.show_deformed {
                        (
                            (n.ux_mm / 1000.0) * self.deform_scale,
                            (n.uy_mm / 1000.0) * self.deform_scale,
                            (n.uz_mm / 1000.0) * self.deform_scale,
                        )
                    } else {
                        (0.0, 0.0, 0.0)
                    };
                    proj_nodes.push(self.project_point(
                        n.x + dx,
                        n.y + dy,
                        n.z + dz,
                        cx,
                        cy,
                        cz,
                        center_2d,
                    ));
                }

                // 4. Detectar nodo o barra bajo el cursor 2D/3D
                self.hovered_node_id = None;
                self.hovered_bar_id = None;
                self.snapped_3d_cursor = None;

                if let Some(mouse_pos) = response.hover_pos() {
                    // Prioridad 1: Imán a Nodos existentes (radio 11 px)
                    let mut min_node_dist = 11.0_f32;
                    for (idx, (npos, _)) in proj_nodes.iter().enumerate() {
                        let d = mouse_pos.distance(*npos);
                        if d < min_node_dist {
                            min_node_dist = d;
                            self.hovered_node_id = Some(idx + 1);
                        }
                    }

                    // Coordenada 3D proyectada sobre la rejilla activa (o en el nodo bajo el cursor)
                    if let Some(nid) = self.hovered_node_id {
                        let n = &rep.nodes[nid - 1];
                        self.snapped_3d_cursor = Some((n.x, n.y, n.z));
                    } else {
                        self.snapped_3d_cursor = Some(self.unproject_to_z_plane(
                            mouse_pos,
                            z_active,
                            cx,
                            cy,
                            cz,
                            center_2d,
                        ));
                    }
                }

                // 5. Ordenar y dibujar barras
                let mut render_bars: Vec<(f32, &BarData, Pos2, Pos2)> =
                    Vec::with_capacity(rep.bars.len());
                for b in &rep.bars {
                    let visible = match b.role.as_str() {
                        "cs" | "ts" => self.show_top_chord,
                        "ci" | "ti" => self.show_bottom_chord,
                        "d" => self.show_diagonals,
                        "v" => self.show_verticals,
                        _ => true,
                    };
                    if !visible
                        || b.node_i == 0
                        || b.node_j == 0
                        || b.node_i > proj_nodes.len()
                        || b.node_j > proj_nodes.len()
                    {
                        continue;
                    }
                    let (pi, di) = proj_nodes[b.node_i - 1];
                    let (pj, dj) = proj_nodes[b.node_j - 1];
                    render_bars.push(((di + dj) * 0.5, b, pi, pj));
                }

                render_bars
                    .sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

                if self.hovered_node_id.is_none() {
                    if let Some(mouse_pos) = response.hover_pos() {
                        let mut min_dist = 7.5_f32;
                        for (_, b, pi, pj) in &render_bars {
                            let d = Self::dist_point_to_segment(mouse_pos, *pi, *pj);
                            if d < min_dist {
                                min_dist = d;
                                self.hovered_bar_id = Some(b.id);
                            }
                        }
                    }
                }

                for (_, b, pi, pj) in &render_bars {
                    let is_selected = self.selected_bar_id == Some(b.id);
                    let is_hovered = self.hovered_bar_id == Some(b.id);

                    let base_color = match self.color_mode {
                        ColorMode::ByRole => match b.role.as_str() {
                            "cs" | "ts" => Color32::from_rgb(55, 165, 255),
                            "ci" | "ti" => Color32::from_rgb(255, 145, 45),
                            "d" => Color32::from_rgb(160, 220, 210),
                            "v" => Color32::from_rgb(230, 210, 70),
                            _ => Color32::LIGHT_GRAY,
                        },
                        ColorMode::ByStressState => match b.state.as_str() {
                            "COMPRESSION" => Color32::from_rgb(255, 75, 75),
                            "TENSION" => Color32::from_rgb(65, 185, 255),
                            _ => Color32::from_rgb(130, 130, 140),
                        },
                        ColorMode::ByTrafficLightDC => {
                            if !b.passes || b.dc_ratio > 1.0 {
                                Color32::from_rgb(255, 50, 50)
                            } else if b.dc_ratio > 0.85 {
                                Color32::from_rgb(255, 210, 50)
                            } else {
                                Color32::from_rgb(60, 225, 110)
                            }
                        }
                    };

                    let (stroke_width, color) = if is_selected {
                        (3.6_f32, Color32::from_rgb(255, 255, 80))
                    } else if is_hovered {
                        (3.0_f32, Color32::WHITE)
                    } else {
                        let w = if b.role == "d" { 1.5_f32 } else { 2.2_f32 };
                        (w, base_color)
                    };

                    painter.line_segment([*pi, *pj], Stroke::new(stroke_width, color));
                }

                // 6. Dibujar Nodos y Símbolos de Apoyo
                for (idx, n) in rep.nodes.iter().enumerate() {
                    let (pos, _) = proj_nodes[idx];
                    let is_sel_node = self.selected_node_id == Some(idx + 1);
                    let is_hov_node = self.hovered_node_id == Some(idx + 1);

                    if self.show_supports && n.is_support {
                        let s = 7.5_f32;
                        let tri = vec![
                            pos,
                            Pos2::new(pos.x - s, pos.y + s * 1.4_f32),
                            Pos2::new(pos.x + s, pos.y + s * 1.4_f32),
                        ];
                        painter.add(egui::Shape::convex_polygon(
                            tri,
                            Color32::from_rgb(40, 210, 100),
                            Stroke::new(1.2_f32, Color32::WHITE),
                        ));
                    }

                    if self.show_nodes {
                        let node_col = if is_sel_node {
                            Color32::from_rgb(80, 255, 120)
                        } else if is_hov_node {
                            Color32::WHITE
                        } else {
                            match n.layer.as_str() {
                                "TOP" => Color32::from_rgb(100, 200, 255),
                                "MID" => Color32::from_rgb(240, 220, 90),
                                _ => Color32::from_rgb(255, 160, 80),
                            }
                        };
                        let r = if is_sel_node || is_hov_node {
                            5.5_f32
                        } else {
                            3.1_f32
                        };
                        painter.circle_filled(pos, r, node_col);
                        if is_sel_node || is_hov_node {
                            painter.circle_stroke(
                                pos,
                                r + 3.0_f32,
                                Stroke::new(1.5_f32, Color32::from_rgb(255, 230, 80)),
                            );
                        }
                    }
                }

                // 7. Previsualizaciones Interactivas de Dibujo 3D (Ghost Cursor, Línea Elástica y Piña Fantasma)
                if let Some((sx, sy, sz)) = self.snapped_3d_cursor {
                    let (cursor_2d, _) = self.project_point(sx, sy, sz, cx, cy, cz, center_2d);

                    match self.active_tool {
                        DrawTool::DrawNode => {
                            painter.circle_filled(
                                cursor_2d,
                                5.5_f32,
                                Color32::from_rgb(80, 255, 140),
                            );
                            painter.circle_stroke(
                                cursor_2d,
                                9.0_f32,
                                Stroke::new(1.5_f32, Color32::WHITE),
                            );
                            painter.text(
                                cursor_2d + Vec2::new(12.0, -12.0),
                                egui::Align2::LEFT_BOTTOM,
                                format!("+Nodo ({:.2}, {:.2}, {:.2})", sx, sy, sz),
                                egui::FontId::monospace(11.5),
                                Color32::from_rgb(120, 255, 160),
                            );
                        }
                        DrawTool::DrawBar => {
                            painter.circle_stroke(
                                cursor_2d,
                                7.5_f32,
                                Stroke::new(2.0_f32, Color32::from_rgb(255, 220, 60)),
                            );
                            if let Some(start_id) = self.bar_start_node_id {
                                if start_id >= 1 && start_id <= rep.nodes.len() {
                                    let n0 = &rep.nodes[start_id - 1];
                                    let (p0, _) = proj_nodes[start_id - 1];
                                    let L_m = ((sx - n0.x).powi(2)
                                        + (sy - n0.y).powi(2)
                                        + (sz - n0.z).powi(2))
                                    .sqrt();
                                    painter.line_segment(
                                        [p0, cursor_2d],
                                        Stroke::new(2.6_f32, Color32::from_rgb(255, 235, 60)),
                                    );
                                    let mid = Pos2::new(
                                        0.5 * (p0.x + cursor_2d.x),
                                        0.5 * (p0.y + cursor_2d.y) - 10.0,
                                    );
                                    painter.text(
                                        mid,
                                        egui::Align2::CENTER_BOTTOM,
                                        format!("L = {:.2} m", L_m),
                                        egui::FontId::monospace(12.0),
                                        Color32::from_rgb(255, 240, 90),
                                    );
                                }
                            }
                        }
                        DrawTool::DrawModule => {
                            let ax = self.grid_step_x.max(0.25);
                            let ay = self.grid_step_y.max(0.25);
                            let h = self.depth_h.max(0.15);
                            let x0 = (sx / ax).floor() * ax;
                            let y0 = (sy / ay).floor() * ay;
                            let (ptl, _) = self.project_point(x0, y0, h, cx, cy, cz, center_2d);
                            let (ptr, _) =
                                self.project_point(x0 + ax, y0, h, cx, cy, cz, center_2d);
                            let (pbr, _) =
                                self.project_point(x0 + ax, y0 + ay, h, cx, cy, cz, center_2d);
                            let (pbl, _) =
                                self.project_point(x0, y0 + ay, h, cx, cy, cz, center_2d);
                            let (papex, _) = self.project_point(
                                x0 + 0.5 * ax,
                                y0 + 0.5 * ay,
                                0.0,
                                cx,
                                cy,
                                cz,
                                center_2d,
                            );

                            let ghost_top =
                                Stroke::new(2.2_f32, Color32::from_rgba_unmultiplied(80, 240, 255, 200));
                            let ghost_diag =
                                Stroke::new(1.8_f32, Color32::from_rgba_unmultiplied(120, 255, 180, 190));
                            painter.line_segment([ptl, ptr], ghost_top);
                            painter.line_segment([ptr, pbr], ghost_top);
                            painter.line_segment([pbr, pbl], ghost_top);
                            painter.line_segment([pbl, ptl], ghost_top);
                            painter.line_segment([ptl, papex], ghost_diag);
                            painter.line_segment([ptr, papex], ghost_diag);
                            painter.line_segment([pbr, papex], ghost_diag);
                            painter.line_segment([pbl, papex], ghost_diag);
                            painter.circle_filled(
                                papex,
                                5.0_f32,
                                Color32::from_rgb(120, 255, 160),
                            );
                        }
                        _ => {}
                    }
                }

                // 8. Ejecutar acciones de clic según la herramienta activa
                if response.clicked() && !shift_held {
                    match self.active_tool {
                        DrawTool::SelectOrbit => {
                            if let Some(nid) = self.hovered_node_id {
                                self.selected_node_id = Some(nid);
                                self.selected_bar_id = None;
                            } else if let Some(bid) = self.hovered_bar_id {
                                self.selected_bar_id = Some(bid);
                                self.selected_node_id = None;
                            }
                        }
                        DrawTool::DrawNode => {
                            if let Some((sx, sy, sz)) = self.snapped_3d_cursor {
                                action_add_node = Some((sx, sy, sz));
                            }
                        }
                        DrawTool::DrawBar => {
                            if let Some(target_nid) = self.hovered_node_id {
                                if let Some(start_nid) = self.bar_start_node_id {
                                    if start_nid != target_nid {
                                        action_add_bar = Some((start_nid, target_nid));
                                    }
                                } else {
                                    self.bar_start_node_id = Some(target_nid);
                                }
                            } else if let Some((sx, sy, sz)) = self.snapped_3d_cursor {
                                if let Some(start_nid) = self.bar_start_node_id {
                                    action_add_bar_to_new_node = Some((start_nid, (sx, sy, sz)));
                                } else {
                                    action_add_node = Some((sx, sy, sz));
                                }
                            }
                        }
                        DrawTool::DrawModule => {
                            if let Some((sx, sy, _)) = self.snapped_3d_cursor {
                                let ax = self.grid_step_x.max(0.25);
                                let ay = self.grid_step_y.max(0.25);
                                let x0 = (sx / ax).floor() * ax;
                                let y0 = (sy / ay).floor() * ay;
                                action_stamp_module = Some((x0, y0));
                            }
                        }
                        DrawTool::ToggleSupport => {
                            if let Some(nid) = self.hovered_node_id {
                                action_toggle_support_node = Some(nid);
                            }
                        }
                        DrawTool::AssignLoad => {
                            if let Some(nid) = self.hovered_node_id {
                                action_assign_load_node = Some(nid);
                            }
                        }
                    }
                }

                if response.secondary_clicked() {
                    if self.active_tool == DrawTool::DrawBar {
                        self.bar_start_node_id = None;
                    } else if self.active_tool == DrawTool::DrawModule {
                        if let Some((sx, sy, _)) = self.snapped_3d_cursor {
                            let ax = self.grid_step_x.max(0.25);
                            let ay = self.grid_step_y.max(0.25);
                            let x0 = (sx / ax).floor() * ax;
                            let y0 = (sy / ay).floor() * ay;
                            action_erase_module = Some((x0, y0));
                        }
                    }
                }

                // 9. Dibujar Tríada Coordenada X, Y, Z y Leyenda Superpuesta
                let triad_origin = Pos2::new(rect.left() + 55.0_f32, rect.bottom() - 55.0_f32);
                let (tx, _) = self.project_point(cx + 1.0, cy, cz, cx, cy, cz, triad_origin);
                let (ty, _) = self.project_point(cx, cy + 1.0, cz, cx, cy, cz, triad_origin);
                let (tz, _) = self.project_point(cx, cy, cz + 1.0, cx, cy, cz, triad_origin);
                let dir_x = (tx - triad_origin).normalized() * 34.0_f32;
                let dir_y = (ty - triad_origin).normalized() * 34.0_f32;
                let dir_z = (tz - triad_origin).normalized() * 34.0_f32;

                painter.line_segment(
                    [triad_origin, triad_origin + dir_x],
                    Stroke::new(2.2_f32, Color32::from_rgb(255, 80, 80)),
                );
                painter.text(
                    triad_origin + dir_x * 1.2_f32,
                    egui::Align2::CENTER_CENTER,
                    "X",
                    egui::FontId::monospace(12.0),
                    Color32::from_rgb(255, 80, 80),
                );
                painter.line_segment(
                    [triad_origin, triad_origin + dir_y],
                    Stroke::new(2.2_f32, Color32::from_rgb(80, 255, 100)),
                );
                painter.text(
                    triad_origin + dir_y * 1.2_f32,
                    egui::Align2::CENTER_CENTER,
                    "Y",
                    egui::FontId::monospace(12.0),
                    Color32::from_rgb(80, 255, 100),
                );
                painter.line_segment(
                    [triad_origin, triad_origin + dir_z],
                    Stroke::new(2.2_f32, Color32::from_rgb(80, 170, 255)),
                );
                painter.text(
                    triad_origin + dir_z * 1.2_f32,
                    egui::Align2::CENTER_CENTER,
                    "Z",
                    egui::FontId::monospace(12.0),
                    Color32::from_rgb(80, 170, 255),
                );

                let overlay_rect = Rect::from_min_size(
                    Pos2::new(rect.left() + 12.0, rect.top() + 12.0),
                    Vec2::new(410.0, 56.0),
                );
                painter.rect_filled(
                    overlay_rect,
                    6.0,
                    Color32::from_rgba_unmultiplied(20, 24, 32, 215),
                );
                painter.text(
                    Pos2::new(overlay_rect.left() + 10.0, overlay_rect.top() + 16.0),
                    egui::Align2::LEFT_CENTER,
                    format!(
                        "MODO: {} | Nodos: {} | Barras: {}",
                        match self.active_tool {
                            DrawTool::SelectOrbit => "Seleccionar / Orbitar",
                            DrawTool::DrawNode => "Dibujar Nodos (Clic en Rejilla)",
                            DrawTool::DrawBar => "Dibujar Barras (Clic Nodo i -> Nodo j)",
                            DrawTool::DrawModule => "Estampar Piña 3D (Clic Izq=+ / Der=-)",
                            DrawTool::ToggleSupport => "Asignar/Quitar Apoyo (Clic Nodo)",
                            DrawTool::AssignLoad => "Asignar Carga Pz (Clic Nodo)",
                        },
                        rep.nodes.len(),
                        rep.bars.len()
                    ),
                    egui::FontId::proportional(13.0),
                    Color32::from_rgb(110, 220, 255),
                );
                painter.text(
                    Pos2::new(overlay_rect.left() + 10.0, overlay_rect.top() + 38.0),
                    egui::Align2::LEFT_CENTER,
                    format!(
                        "Auto-Cálculo Julia ({:.1} ms) | Flecha: {:.2} mm | Acero: {:.2} kg/m²",
                        rep.solve_time_ms, rep.max_deflection_mm, rep.steel_kg_m2
                    ),
                    egui::FontId::monospace(11.5),
                    Color32::LIGHT_GRAY,
                );
            }

            // Ejecutar mutaciones de dibujo interactivo y disparar auto-cálculo en Julia
            if let Some((nx, ny, nz)) = action_add_node {
                let nid = self.find_or_insert_node(
                    nx,
                    ny,
                    nz,
                    self.new_node_is_support,
                    self.new_node_load_z_kg,
                );
                self.selected_node_id = Some(nid);
                if self.active_tool == DrawTool::DrawBar {
                    self.bar_start_node_id = Some(nid);
                }
                self.trigger_custom_solve();
            }
            if let Some((ni, nj)) = action_add_bar {
                let role_opt = if self.new_bar_role == "AUTO" {
                    None
                } else {
                    Some(self.new_bar_role.clone())
                };
                let bid = self.find_or_insert_bar(ni, nj, role_opt.as_deref());
                self.selected_bar_id = bid;
                self.bar_start_node_id = Some(nj); // Encadenar siguiente barra
                self.trigger_custom_solve();
            }
            if let Some((ni, (nx, ny, nz))) = action_add_bar_to_new_node {
                let nj = self.find_or_insert_node(
                    nx,
                    ny,
                    nz,
                    self.new_node_is_support,
                    self.new_node_load_z_kg,
                );
                let role_opt = if self.new_bar_role == "AUTO" {
                    None
                } else {
                    Some(self.new_bar_role.clone())
                };
                let bid = self.find_or_insert_bar(ni, nj, role_opt.as_deref());
                self.selected_bar_id = bid;
                self.bar_start_node_id = Some(nj);
                self.trigger_custom_solve();
            }
            if let Some((x0, y0)) = action_stamp_module {
                self.stamp_3d_module_at(x0, y0);
            }
            if let Some((x0, y0)) = action_erase_module {
                self.erase_3d_module_at(x0, y0);
            }
            if let Some(nid) = action_toggle_support_node {
                if let Some(rep) = &mut self.report {
                    if nid >= 1 && nid <= rep.nodes.len() {
                        rep.nodes[nid - 1].is_support = !rep.nodes[nid - 1].is_support;
                    }
                }
                self.trigger_custom_solve();
            }
            if let Some(nid) = action_assign_load_node {
                if let Some(rep) = &mut self.report {
                    if nid >= 1 && nid <= rep.nodes.len() {
                        rep.nodes[nid - 1].load_z_kg = self.new_node_load_z_kg;
                    }
                }
                self.trigger_custom_solve();
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("TFEM — CAD 3D Interactivo y Auto-Cálculo de TRIDILOSA (Rust + Julia)")
            .with_inner_size([1460.0, 900.0])
            .with_min_inner_size([1024.0, 680.0])
            .with_visible(true)
            .with_active(true),
        ..Default::default()
    };

    eframe::run_native(
        "TFEM Tridilosa 3D",
        native_options,
        Box::new(|_cc| Ok(Box::new(TfemApp::default()))),
    )
}
