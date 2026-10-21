# Guarded native input — 2026-10-21

Frozen executable SHA256317e92396954dcbb21237e8bdabf7717a2ec31acc71c300866e2e0a207310f2e. Dedicated real Win32 fixture PID17180. Overlay truePID5192/falsePID10668. One1600x900DPI96monitor. No personal application was used as a test fixture.

1. Real maximize via native button; click(18,74) and visible B2_GUARD_EDGE_INPUT_PASS typing: [image](maximized-edge-input.jpg), [accessibility](maximized-edge-input.txt).
2. Native restore; real title drag from(400,15)to(213,15) moved DWM origin187→0 while y140 stayed unchanged. Focus edit at(14,90), then click(1,220) at screenx1,y360. The helper accepted the point as belonging to the fixture; typing B2_NORMAL_STRAIGHT_GUARD_PASS appeared: [image](normal-straight-edge-input.jpg), [accessibility](normal-straight-edge-input.txt).
3. Restart only the dev overlay with yield_to_taskbar=false. Fresh observe, click(1,220), type B2_FALSE_POLICY_EDGE_PASS: [image](yield-false-edge-input.jpg), [accessibility](yield-false-edge-input.txt). Normal-window guard remains active when taskbar policy is disabled.
4. Real Alt+F4 closed the dedicated fixture; its cleanup returned DXGI to windowed. Dev overlay exited through its unique quit command. No WPF Awl operation, taskbar settings mutation or work-area reservation.

These are delivered real pointer/keyboard scenarios; helper activation assists focus and does not isolate unaided first-click. Earlier minimized/user-input helper deadlock is not relabeled a pass; owner restored the fixture and fresh observations then succeeded. Existing owner-reported unaided first-click/snap/desktop results retain their earlier scope.

[Native23-case region coverage](region-coverage23.txt):1,586,512painted pixels, zero base-region clipping. Separate real taskbar snapshot A/B readback/native membership is under ../../taskbar/native-ab-pixels-input.txt. No native video is claimed. Screenshots were visually reviewed and contain only dedicated fixture text/test markers (and OS taskbar icons in the maximized capture).
