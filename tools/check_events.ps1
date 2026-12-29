# tools/check_events.ps1 <folder of a package> <file>: listens to the events that
# ONNX Runtime would send to Microsoft through Windows, while its library is used
# without what the port does against them (they have to be seen, or this check
# would notice nothing), and while the port converts a file (none may come). Needs
# the rights of an administrator, Python for the first part, and the models.
$ErrorActionPreference = 'Stop'
$package = (Resolve-Path $args[0]).Path
$file = (Resolve-Path $args[1]).Path
$provider = '3a26b1ff-7484-7484-7484-15261f42614d' # Microsoft.ML.ONNXRuntime
# ONNX Runtime is silent on machines that build programs.
foreach ($name in 'CI', 'GITHUB_ACTIONS', 'TF_BUILD', 'BUILD_BUILDID') { Remove-Item "env:$name" -ErrorAction SilentlyContinue }

function Get-Events([string] $name, [scriptblock] $run) {
    $trace = Join-Path $env:TEMP "$name.etl"
    logman create trace $name -p "{$provider}" 0xffffffffffffffff 0xff -o $trace -ets | Out-Null
    if ($LASTEXITCODE) { throw 'no trace was started' }
    try { & $run | Out-Host } finally { logman stop $name -ets | Out-Null }
    $found = @(Get-WinEvent -Path $trace -Oldest -ErrorAction SilentlyContinue | Where-Object { $_.ProviderId -eq $provider })
    Remove-Item $trace
    $found.Count
}

# OrtGetApiBase()->GetApi(24)->CreateEnv, the fourth function
$code = @'
import ctypes as C, os, sys
os.add_dll_directory(os.path.dirname(sys.argv[1]))
library = C.CDLL(sys.argv[1])
library.OrtGetApiBase.restype = C.POINTER(C.c_void_p)
api = C.CFUNCTYPE(C.POINTER(C.c_void_p), C.c_uint32)(library.OrtGetApiBase()[0])(24)
env = C.c_void_p()
assert not C.CFUNCTYPE(C.c_void_p, C.c_int, C.c_char_p, C.c_void_p)(api[3])(2, b"x", C.byref(env))
'@
$code | Set-Content (Join-Path $env:TEMP 'events.py')
$library = Join-Path $package 'onnxruntime.dll'
$without = Get-Events 'without' { python (Join-Path $env:TEMP 'events.py') $library; if ($LASTEXITCODE) { throw 'the library does not work' } }
$env:ORT_RUNNING_UNIT_TESTS = '1'
$with = Get-Events 'with' { python (Join-Path $env:TEMP 'events.py') $library }
Remove-Item env:ORT_RUNNING_UNIT_TESTS
$port = Get-Events 'port' {
    & (Join-Path $package 'mineru-kit.exe') parse $file --tier basic -o (Join-Path $env:TEMP 'events.md')
    if ($LASTEXITCODE) { throw 'the file was not converted' }
}
"events: $without of the library alone, $with with ORT_RUNNING_UNIT_TESTS, $port of the port"
if (-not $without) { 'FAILED: the check notices nothing'; exit 1 }
if ($with -or $port) { 'FAILED: ONNX Runtime sends events'; exit 1 }
'PASS'
