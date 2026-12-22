# Flows

A flow is one thing a person sets out to do. Each page has a diagram, the screens and the
components that belong to it.

```mermaid
flowchart LR
    boot([Start-up]) -->|Start| sequence
    subgraph screens [L1 / R1 go round the screens in this order]
        direction LR
        P[PATTERN] --> MX[MIXER] --> D[DRUMS] --> S[SYNTHS] --> G[GRANULAR] --> A[ARRANGER] --> R[ROUTER] --> F[FLOW] --> E[EFFECTS] --> SA[SAMPLES] --> P
    end
    sequence[Writing a beat] --- sound[Shaping sounds] --- arrange[Building a song] --- mix[Mixing and effects]
    project[Help, presets, saving] -.over any screen.-> screens
    controller[Maschine Mikro] -.mirrors or drives.-> screens
```

| Flow | Screens |
|---|---|
| [Start-up](boot.md) | Title |
| [Moving between screens](navigate.md) | every screen |
| [Writing a beat](sequence.md) | PATTERN, piano roll |
| [Shaping sounds](sound.md) | DRUMS, SYNTHS, GRANULAR, SAMPLES, pickers |
| [Building a song](arrange.md) | ARRANGER |
| [Mixing and effects](mix.md) | MIXER, ROUTER, FLOW, EFFECTS, quick filter |
| [Help, presets, saving](project.md) | help box, preset list |
| [Maschine Mikro](controller.md) | second screen and overlays |
