[CmdletBinding()]
param()

foreach ($procName in @("marzanna-peek", "marzanna-daemon")) {
    $procs = Get-Process -Name $procName -ErrorAction SilentlyContinue
    if ($procs) {
        Write-Host "[Marzanna] Stopping $procName..." -ForegroundColor Yellow
        $procs | Stop-Process -Force
    }
}
Write-Host "[Marzanna] Background processes banished." -ForegroundColor Cyan
