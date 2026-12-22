# Tracking plan
| Stage | Status | Remaining |
|---|---|---|
| 1 Step detection finalization | Code written, simulated tests only. NOT verified | CI APK build, phone tests, threshold tuning from recorded data, vertical/diagonal shake with rotation |
| 2 Vehicle detection | Code written, simulated only | Road tests, tuning, slow traffic, event history, notification buttons (needs Stage 3) |
| 3A Keep-alive foreground service | Code written; Android target type-check and javac pass; APK not built | CI build, screen-off phone test |
| 3A location fix | COARSE + FINE requested together; ride adds location type to the service | CI build, grant location on Android 12+, screen-off ride |
| 3B Background state, notification actions, recovery | Not started | See brief |
| 4 GPS route tracking | Not started (only bike distance exists) | Filtering, route storage, local polyline, history |
| 5 Integration and optimization | Not started | Diagnostics, sensor sampling, battery measurement |
| 6 Final testing and release | Not started | Device matrix, field tests, versionCode, release notes |

Vehicle detection is only fully useful after Stage 3, because sensors pause in the background.
