# DSP Load

Point: `DspLoadEp` · Implementation: `CoreDspLoad`

Draws the DSP analysis window. It shows engine load, block-size guidance, and
the current analysis data gathered by the engine process. Opening it is handled
by the top bar CPU control.

Reads: `DspAnalysisView`, `AppShellState.dsp_open`.
