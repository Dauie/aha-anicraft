# GUI VERSIONINFO is an explicit channel contract, not the CLI's version string.
function Assert-StudioGui($Info, [string] $Version, [string] $Channel, $Header, [int] $Machine) {
  if ($null -eq $Info -or $null -eq $Header -or [string]::IsNullOrWhiteSpace($Version)) { throw 'missing GUI metadata' }
  if ($Machine -notin @(0x14C, 0x8664, 0xAA64) -or $Header.Machine -ne $Machine -or $Header.Subsystem -ne 2) {
    throw 'GUI architecture or subsystem mismatch'
  }
  if ($Channel -ceq 'stable') {
    # A stable release is a numeric workspace version. Unknown/pre-release schemes require review.
    if ($Version -cnotmatch '\A(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\z') { throw 'not a stable version' }
    $name = 'Aha Flipbook'
    $description = 'Aha Flipbook 2D vector animation studio'
  } elseif ($Channel -ceq 'nightly-v1') {
    if ($Machine -ne 0x8664 -or $Version -cnotmatch '\A[0-9]+\.[0-9]+\.[0-9]+-nightly\.[0-9]{8}\.[0-9]+\.[0-9]+\.g[a-f0-9]{12}\z') { throw 'not a Nightly identity' }
    $name = 'Aha Flipbook Nightly'
    $description = 'Aha Flipbook Nightly animation studio'
  } else { throw 'unknown build channel' }
  $expected = @{
    ProductName = $name; ProductVersion = $Version; FileDescription = $description
    InternalName = 'anicraft'; OriginalFilename = 'anicraft.exe'; Comments = 'anicraft/' + $Channel
  }
  foreach ($key in $expected.Keys) {
    if ($Info.$key -isnot [string] -or -not [string]::Equals($Info.$key, $expected[$key], [StringComparison]::Ordinal)) {
      throw "GUI metadata missing or mismatched: $key"
    }
  }
}

function Read-StudioHeader([string] $Path) {
  $b = [IO.File]::ReadAllBytes($Path)
  if ($b.Length -lt 64 -or [BitConverter]::ToUInt16($b, 0) -ne 0x5A4D) { throw 'missing DOS header' }
  $p = [BitConverter]::ToInt32($b, 60)
  if ($p -lt 64 -or $p -gt $b.Length - 94 -or [BitConverter]::ToUInt32($b, $p) -ne 0x4550) { throw 'missing PE header' }
  $size = [BitConverter]::ToUInt16($b, $p + 20)
  $flags = [BitConverter]::ToUInt16($b, $p + 22)
  $machine = [BitConverter]::ToUInt16($b, $p + 4)
  $magic = if ($machine -eq 0x14C) { 0x10B } else { 0x20B }
  if ($size -lt 70 -or $p + 24 + $size -gt $b.Length -or ($flags -band 0x2002) -ne 2 -or
      [BitConverter]::ToUInt16($b, $p + 24) -ne $magic) { throw 'not a valid executable header' }
  return @{ Machine = $machine; Subsystem = [BitConverter]::ToUInt16($b, $p + 92) }
}
