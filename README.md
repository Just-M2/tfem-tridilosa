# TFEM — Tridilosa Finite Element & Matrix Analyzer

[![Language: Julia](https://img.shields.io/badge/Solver-Julia-9558B2?logo=julia&logoColor=white)](https://julialang.org/)
[![Language: Rust](https://img.shields.io/badge/3D_GUI-Rust_(egui)-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Domain: Structural Engineering](https://img.shields.io/badge/Domain-Computational_Structural_Engineering-1f6feb)](#overview)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

> **A dedicated desktop computational structural engineering platform for the 3D topological generation, matrix stiffness analysis, and code-compliant design of *Tridilosa* hybrid steel–concrete space trusses.**

---

## Overview

**Tridilosa**—invented and patented in 1966 by Mexican structural engineer **Heberto Castillo Martínez**—is a three-dimensional composite steel–concrete space truss that eliminates cracked, non-structural concrete in tension zones (reducing dead load by up to ~66% compared to conventional solid slabs) while forcing concrete into pure compression and steel chords/diagonals into pure axial action.

Despite its structural efficiency and historical impact across Mexico and Latin America, modern commercial finite-element tools rarely encode the exact tripartite architectural/structural grammar of Tridilosa (**Tridicapiteles**, **Triditrabes**, **Tridilosa Tapa** with Gerber hinge boundary conditions, and nodal gusset-plate cut discounts).

**TFEM** bridges this gap with a high-performance hybrid architecture:

* **Scientific Numerical Engine (`julia_engine/`):** Written in **Julia**, implementing both the **3D Direct Stiffness Matrix Method** ($[K]\{D\}=\{P\}$) and **Heberto Castillo's Simplified Method (HCM)**, along with topological generators for `V`, `W`, `X`, and multi-layer `XX` space-truss geometries, composite moment of inertia (Steiner's theorem), AISC ASD / RCDF-2004 member buckling & tension checks, and exact fabrication cut-length calculations.
* **Native 3D CAD / Structural GUI (`rust_gui/`):** Written in **Rust** (`eframe`/`egui`), providing interactive 3D node-and-line visualization, demand-to-capacity (D/C) traffic-light stress coloring, layer management, and JSON IPC with the Julia solver daemon.
* **Deterministic Verification (`tests/`):** Automated validation suite checking AISC steel section capacities, geometric secant limits ($\sec\theta \le 1.50$), nodal weld clearances, and analytical benchmarks against *TRIDILOSA, Mis apuntes de trabajo* (Arq. Javier Castillo Juárez).

---

## Architecture

```text
tfem-tridilosa/
├── julia_engine/
│   ├── src/
│   │   ├── TridilosaCore.jl       # Core data structures, materials & unit checks
│   │   ├── Catalogs.jl            # AISC / NMX structural steel catalogs (angles, PTR, tubes)
│   │   ├── GeometryGenerator.jl   # 3D topological generators (V, W, X, XX, Gerber boards)
│   │   └── MatrixSolver.jl        # 3D stiffness matrix assembly, solver & HCM verification
│   ├── cli_solve.jl               # Headless CLI solver interface (JSON in/out)
│   ├── daemon_server.jl           # Persistent Julia numerical daemon for low-latency IPC
│   └── default_model.json         # Reference parametric structural model
├── rust_gui/
│   ├── Cargo.toml                 # Rust GUI manifest (eframe / egui / serde)
│   └── src/main.rs                # 3D wireframe viewport, inspector & solver bridge
├── tests/
│   └── test_manual_validation.jl  # Analytical & manual-benchmark verification suite
└── docs/
    ├── 01_Arquitectura_y_Teoria_TFEM.md
    ├── 02_Manual_Matematico_Tridilosa.md
    ├── 03_Especificacion_GUI_y_Datos.md
    └── TEORIA_TRIDILOSA.md
```

---

## Core Engineering Rules Encoded

TFEM deterministically enforces the geometric and mechanical invariants of the Tridilosa system:

1. **Optimal Depth Ratio:** $L/12 \le H \le L/10$ (down to $L/20$ under strict RCDF-2004 serviceability deflection checks $L/240 + 5\text{ mm}$).
2. **Tripartite Structural Hierarchy:** $H_{\text{Tapa}} \le H_{\text{Triditrabe}} \le H_{\text{Tridicapitel}}$.
3. **Equal-Bar Spatial Modulation:** $LM = AM = \sqrt{2}\, h_{\text{layer}}$ so chord and diagonal lengths match for industrialized fabrication.
4. **Spatial Secant Constraint:** $\sec\theta = L_d / h_{\text{layer}} \le 1.50$ to prevent shallow, shear-inefficient diagonals.
5. **Composite Action & Fabrication Geometry:** Concrete compression slab integration, nodal gusset plate A-36 sizing, electrode weld clearances ($\ge 1/8"$ buildings / $\ge 3/16"$ bridges), and true member cut lengths.

---

## Quick Start

### 1. Run Julia Verification Tests
```bash
julia tests/test_manual_validation.jl
```

### 2. Run Headless CLI Analysis
```bash
julia julia_engine/cli_solve.jl julia_engine/default_model.json
```

### 3. Launch Native 3D Rust GUI
```bash
cd rust_gui
cargo run --release
```

---

## Human-Directed AI-Assisted Engineering

This project is led and validated by **Yeltsin Jaitovich Martínez Martínez** (Architecture Program, National Autonomous University of Mexico — UNAM, FES Aragón). All structural theory, architectural modulation criteria, and numerical benchmarks are human-directed and verified against engineering literature and deterministic test suites. Code generation, refactoring, and cross-language Rust/Julia integration were accelerated through modern agentic AI workflows (including **Gemini / Antigravity**, **Codex / ChatGPT**, and **DeepSeek Harness**).

**Research Roadmap:** Integrating long-context scientific reasoning LLMs via API for automated multi-objective topological optimization, architectural floor-plan-to-Tridilosa modulation synthesis, and formal code-compliance auditing.

---

## Disclaimer & License

TFEM is an academic and computational structural engineering research tool. It does not replace certified structural calculations signed by a licensed Structural Engineer (*DRO / CSE*) for final construction. Released under the [MIT License](LICENSE).
