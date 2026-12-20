//! The public project registry for the Luminous Dynamics website.
//!
//! Each entry is a pointer and a carefully bounded summary, not a product
//! certification. Project repositories remain authoritative for live status.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProjectInfo {
    pub slug: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub status: &'static str,
    pub description: &'static str,
    pub repository: &'static str,
    pub featured: bool,
}

pub const PROJECTS: &[ProjectInfo] = &[
    ProjectInfo {
        slug: "symthaea",
        name: "Symthaea",
        category: "COGNITIVE ARCHITECTURE",
        status: "Active research",
        description: "Hyperdimensional computing, continuous-time dynamics, cognitive instrumentation and privacy-preserving verification. The project does not claim to prove machine consciousness or AGI.",
        repository: "https://github.com/Luminous-Dynamics/symthaea",
        featured: true,
    },
    ProjectInfo {
        slug: "mycelix",
        name: "Mycelix",
        category: "DECENTRALIZED COORDINATION",
        status: "Pre-alpha",
        description: "Agent-centric identity, consent, credentials, governance and commons infrastructure on Holochain. Maturity varies by cluster; many components remain research-stage.",
        repository: "https://github.com/Luminous-Dynamics/mycelix",
        featured: true,
    },
    ProjectInfo {
        slug: "symtropy",
        name: "Symtropy",
        category: "MATH & SIMULATION",
        status: "Active engineering",
        description: "Reusable N-dimensional geometry, physics and state-coupled simulation components for research, games and embodied systems.",
        repository: "https://github.com/Luminous-Dynamics/symtropy",
        featured: true,
    },
    ProjectInfo {
        slug: "luminous-platform",
        name: "Luminous Platform",
        category: "REPRODUCIBLE INFRASTRUCTURE",
        status: "Active engineering",
        description: "A portfolio of reproducible infrastructure and operating-system tools, including Nixward, Sovereign Boot and Luminous Edge. Safety and recovery boundaries are explicit design requirements.",
        repository: "https://github.com/Luminous-Dynamics/luminous-platform",
        featured: false,
    },
    ProjectInfo {
        slug: "xenia",
        name: "Xenia",
        category: "SECURE COMMUNICATIONS",
        status: "Pre-alpha",
        description: "Peer-to-peer remote-session software with cryptographic session integrity, operator roles and consent workflows. It is not a production-ready or independently audited security system.",
        repository: "https://github.com/Luminous-Dynamics/xenia-peer",
        featured: true,
    },
    ProjectInfo {
        slug: "sol-atlas",
        name: "Sol Atlas",
        category: "ENERGY SYSTEMS",
        status: "Research demonstrator",
        description: "An interactive globe for exploring energy infrastructure, resource assumptions and transition scenarios. Simulated layers and planning concepts are not verified operating assets or investment offers.",
        repository: "https://github.com/Luminous-Dynamics/sol-atlas-leptos",
        featured: true,
    },
    ProjectInfo {
        slug: "spark-engine",
        name: "Spark Engine",
        category: "PHYSICS & EXPERIMENT DESIGN",
        status: "Experimental research",
        description: "A Rust toolkit for investigating reported lattice-confinement-fusion anomalies through standard physics, uncertainty analysis and discriminating experiment design. It is a research tool, not a power source.",
        repository: "https://github.com/Luminous-Dynamics/spark-engine",
        featured: false,
    },
    ProjectInfo {
        slug: "symthaea-muse",
        name: "Symthaea Muse",
        category: "CREATIVE SYSTEMS",
        status: "Research demonstrator",
        description: "Symbolic composition and music research focused on reproducible creative artifacts and transparent source material.",
        repository: "https://github.com/Luminous-Dynamics/symthaea",
        featured: false,
    },
    ProjectInfo {
        slug: "nix-signature-policy",
        name: "Nix Signature Policy",
        category: "SOFTWARE TRUST",
        status: "Active research",
        description: "A deterministic reference evaluator and conformance suite for composable signature authorization, policy migration and rollback resistance in Nix.",
        repository: "https://github.com/Luminous-Dynamics/nix-signature-policy",
        featured: false,
    },
    ProjectInfo {
        slug: "nixward",
        name: "Nixward",
        category: "SYSTEM MANAGEMENT",
        status: "Active engineering",
        description: "Evidence-bound NixOS management: observe, plan, validate, authorize, snapshot, apply, verify and recover. Cognitive signals are advisory, not machine-mutation authority.",
        repository: "https://github.com/Luminous-Dynamics/nixward",
        featured: false,
    },
];

pub fn featured_projects() -> impl Iterator<Item = &'static ProjectInfo> {
    PROJECTS.iter().filter(|project| project.featured)
}
