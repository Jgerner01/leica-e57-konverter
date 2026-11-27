# Zweck: Rust-JPEG-XR-Rohwerte bitweise mit Windows WIC/WPF vergleichen.
# Hardware: RTC360 / Windows-PC. Autor: Codex fuer Johann Gerner.
param([Parameter(Mandatory = $true)][string]$Scan)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName PresentationCore
if (-not ('RangeComparison' -as [type])) {
Add-Type -TypeDefinition @'
// Zweck: Float32-Vergleich ohne Umwandlung des Rohdatenrasters.
// Hardware: Windows-PC. Autor: Codex fuer Johann Gerner.
public sealed class RangeComparison {
    public long Samples;
    public long DifferentBitPatterns;
    public long NonfinitePairs;
    public long FirstDifference = -1;
    public double MaxFiniteAbsoluteDifference;
    public static RangeComparison Compare(byte[] a, byte[] b) {
        const int FloatBytes = 4;
        if (a.Length != b.Length || a.Length % FloatBytes != 0)
            throw new System.ArgumentException("Unterschiedliche oder ungueltige Rasterlaenge");
        var result = new RangeComparison();
        for (int offset = 0; offset < a.Length; offset += FloatBytes) {
            int left = System.BitConverter.ToInt32(a, offset);
            int right = System.BitConverter.ToInt32(b, offset);
            if (left != right) {
                result.DifferentBitPatterns++;
                if (result.FirstDifference < 0) result.FirstDifference = offset / FloatBytes;
            }
            float x = System.BitConverter.ToSingle(a, offset);
            float y = System.BitConverter.ToSingle(b, offset);
            if (float.IsNaN(x) || float.IsInfinity(x) || float.IsNaN(y) || float.IsInfinity(y))
                result.NonfinitePairs++;
            else result.MaxFiniteAbsoluteDifference = System.Math.Max(result.MaxFiniteAbsoluteDifference, System.Math.Abs((double)x - y));
            result.Samples++;
        }
        return result;
    }
}
'@
}
# Eine absichtlich unterschiedliche Probe muss vom Vergleich erkannt werden.
$selfTest = [RangeComparison]::Compare([BitConverter]::GetBytes([single]1.0), [BitConverter]::GetBytes([single]2.0))
if ($selfTest.DifferentBitPatterns -ne 1 -or $selfTest.MaxFiniteAbsoluteDifference -ne 1.0 -or $selfTest.FirstDifference -ne 0) { throw 'Interner Vergleichstest fehlgeschlagen' }
$projectRoot = Split-Path $PSScriptRoot -Parent
$probe = 'C:/rust-target/leica-e57-konverter/release/examples/range_decoder_probe.exe'
$temporaryDirectory = 'C:/rust-target/leica-e57-konverter/decoder-probe'
[void][System.IO.Directory]::CreateDirectory($temporaryDirectory)
$temporary = Join-Path $temporaryDirectory ([guid]::NewGuid().ToString() + '.f32')
$source = (Resolve-Path -LiteralPath $Scan).Path
$reader = [System.IO.BinaryReader]::new([System.IO.File]::OpenRead($source))
$stream = $null
try {
    $header = $reader.ReadBytes(28)
    if ($header.Length -ne 28 -or [Text.Encoding]::ASCII.GetString($header, 0, 4) -ne 'SCV6') { throw 'Ungueltiger SCV6-Header' }
    $rows = [BitConverter]::ToUInt32($header, 8)
    $length = [BitConverter]::ToUInt32($header, 12)
    $columns = [BitConverter]::ToUInt32($header, 16)
    $maxBytes = 128 * 1024 * 1024
    $floatBytes = 4
    if ($length -gt $maxBytes -or [long]$rows * $columns * $floatBytes -gt $maxBytes) { throw 'Raster/Block zu gross' }
    $payload = $reader.ReadBytes($length)
    if ($payload.Length -ne $length) { throw 'JPEG-XR-Block abgeschnitten' }
    $stream = [System.IO.MemoryStream]::new($payload, $false)
    $decoder = [System.Windows.Media.Imaging.WmpBitmapDecoder]::new($stream, [System.Windows.Media.Imaging.BitmapCreateOptions]::PreservePixelFormat, [System.Windows.Media.Imaging.BitmapCacheOption]::OnLoad)
    if ($decoder.Frames.Count -ne 1) { throw 'Genau ein JPEG-XR-Bild erwartet' }
    $frame = $decoder.Frames[0]
    if ($frame.PixelWidth -ne $columns -or $frame.PixelHeight -ne $rows -or $frame.Format -ne [System.Windows.Media.PixelFormats]::Gray32Float) { throw "Unerwartetes WIC-Raster: $($frame.Format)" }
    $stride = [int]$columns * $floatBytes
    $native = [byte[]]::new([int]$rows * $stride)
    $frame.CopyPixels($native, $stride, 0)
    & $probe $source $temporary
    if ($LASTEXITCODE -ne 0) { throw 'Rust-Decoder fehlgeschlagen' }
    $rust = [System.IO.File]::ReadAllBytes($temporary)
    $comparison = [RangeComparison]::Compare($rust, $native)
    $sha = [System.Security.Cryptography.SHA256]::Create()
    try {
        $rustHash = [BitConverter]::ToString($sha.ComputeHash($rust)).Replace('-', '').ToLowerInvariant()
        $nativeHash = [BitConverter]::ToString($sha.ComputeHash($native)).Replace('-', '').ToLowerInvariant()
    } finally { $sha.Dispose() }
    [pscustomobject]@{
        source = $source; rows = $rows; columns = $columns; pixel_format = $frame.Format.ToString()
        rust_decoder = 'openreadout-jpegxr 0.4.0'; reference_decoder = 'Windows WIC via WPF WmpBitmapDecoder'
        windows_version = [Environment]::OSVersion.Version.ToString()
        comparison = $comparison; rust_sha256 = $rustHash; wic_sha256 = $nativeHash
        geometry_verified = $false
    } | ConvertTo-Json -Depth 5
} finally {
    $reader.Dispose()
    if ($null -ne $stream) { $stream.Dispose() }
    if (Test-Path -LiteralPath $temporary) { Remove-Item -LiteralPath $temporary }
}
