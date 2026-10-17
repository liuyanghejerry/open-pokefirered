# Map lifecycle binding runtime evidence

Run `PYTHONPATH=firered/tools python3 firered/tools/check_studio_dialogue_runtime.py --map-bindings --output <new-directory>`.

The fixture authors two maps, structural scripts, reciprocal warps and lifecycle bindings through Studio tools in an isolated project. The real engine verifies initial load/resume, warp transition/load/resume and saved state. Return-to-field dispatch is invoked directly; the complete post-battle return path is not exercised. Source assets remain unchanged. This is a tool-plan fixture, not a new live model generation test.
