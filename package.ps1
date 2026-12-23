# Build a per-user MSI using the Windows SDK runtime already shipped with Windows.
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
cargo build --locked --release
if ($LASTEXITCODE) { throw 'cargo build failed' }
$version = (Get-Item target/release/christmas-elf.exe).VersionInfo.ProductVersion
if ($version -ne '1.0.2') { throw "Unexpected product version $version" }
$output = Join-Path $PSScriptRoot "dist\$version"
New-Item -ItemType Directory -Force $output | Out-Null
Copy-Item target/release/christmas-elf.exe -Destination "$output\ChristmasElf.exe"
$exe = Get-Item "$output\ChristmasElf.exe"
$msi = "$output\ChristmasElf-$version.msi"
$cab = "$PSScriptRoot\target\elf.cab"
makecab /D CompressionType=MSZIP $exe.FullName $cab | Out-Null
if ($LASTEXITCODE) { throw 'makecab failed' }
$installer = New-Object -ComObject WindowsInstaller.Installer
$db = $installer.OpenDatabase($msi,3)
function Invoke-MsiSql([string]$sql) {
    $view = $db.OpenView($sql)
    $view.Execute()
    $view.Close()
}
function Add-MsiTable($name,$schema,$rows) {
    $cols = $schema.Split(',') | ForEach-Object { "$([char]96)$($_.Split(' ')[0])$([char]96) $($_.Substring($_.IndexOf(' ')+1))" }
    $names = ($cols | ForEach-Object { $_.Split(' ')[0] }) -join ','
    $pk = $names.Split(',')[0]
    Invoke-MsiSql "CREATE TABLE $([char]96)$name$([char]96) ($($cols -join ',') PRIMARY KEY $pk)"
    foreach ($row in $rows) {
        Invoke-MsiSql "INSERT INTO $([char]96)$name$([char]96) ($names) VALUES ($row)"
    }
}
$summary=$db.SummaryInformation(20)
$summary.Property(2)='Installation Database'
$summary.Property(3)='Christmas Elf'
$summary.Property(4)='Christmas Desktop Pet'
$summary.Property(7)='x64;1033'
$summary.Property(9)=[guid]::NewGuid().ToString('B').ToUpper()
$summary.Property(14)=500
$summary.Property(15)=10
$summary.Persist()
Add-MsiTable Property 'Property CHAR(72) NOT NULL,Value CHAR(0) NOT NULL' @(
"'ProductCode','{1F13C230-4980-4182-91CC-6CDB076530F9}'",
"'UpgradeCode','{F05AF3AF-8553-40C1-944E-0571D826B310}'",
"'ProductName','Christmas Elf 1.0.2'","'ProductVersion','1.0.2'","'ProductLanguage','1033'",
"'SecureCustomProperties','PREVIOUS_ELF'",
"'Manufacturer','Christmas Desktop Pet'","'INSTALLLEVEL','1'")
Invoke-MsiSql 'CREATE TABLE `Upgrade` (`UpgradeCode` CHAR(38) NOT NULL,`VersionMin` CHAR(20),`VersionMax` CHAR(20),`Language` CHAR(255),`Attributes` LONG NOT NULL,`Remove` CHAR(255),`ActionProperty` CHAR(72) NOT NULL PRIMARY KEY `UpgradeCode`,`VersionMin`,`VersionMax`,`Language`,`Attributes`)'
Invoke-MsiSql "INSERT INTO ``Upgrade`` (``UpgradeCode``,``VersionMin``,``VersionMax``,``Language``,``Attributes``,``Remove``,``ActionProperty``) VALUES ('{F05AF3AF-8553-40C1-944E-0571D826B310}','1.0.0','1.0.2','1033',768,NULL,'PREVIOUS_ELF')"
Add-MsiTable Directory 'Directory CHAR(72) NOT NULL,Directory_Parent CHAR(72),DefaultDir CHAR(255) NOT NULL' @(
"'TARGETDIR',NULL,'SourceDir'","'LocalAppDataFolder','TARGETDIR','.'","'INSTALLDIR','LocalAppDataFolder','Elf|ChristmasDesktopPet'","'ProgramMenuFolder','TARGETDIR','.'")
Add-MsiTable Feature 'Feature CHAR(38) NOT NULL,Feature_Parent CHAR(38),Title CHAR(64),Description CHAR(255),Display SHORT,Level SHORT NOT NULL,Directory_ CHAR(72),Attributes SHORT NOT NULL' @("'Main',NULL,'Christmas Elf',NULL,1,1,'INSTALLDIR',0")
Add-MsiTable Component 'Component CHAR(72) NOT NULL,ComponentId CHAR(38),Directory_ CHAR(72) NOT NULL,Attributes SHORT NOT NULL,Condition CHAR(255),KeyPath CHAR(72)' @("'Elf','{C9B81F1D-A725-4344-89EA-0EAA5E1D1172}','INSTALLDIR',256,NULL,'ChristmasElf.exe'")
Add-MsiTable FeatureComponents 'Feature_ CHAR(38) NOT NULL,Component_ CHAR(72) NOT NULL' @("'Main','Elf'")
Add-MsiTable File 'File CHAR(72) NOT NULL,Component_ CHAR(72) NOT NULL,FileName CHAR(255) NOT NULL,FileSize LONG NOT NULL,Version CHAR(72),Language CHAR(20),Attributes SHORT,Sequence SHORT NOT NULL' @("'ChristmasElf.exe','Elf','Elf.exe|ChristmasElf.exe',$($exe.Length),NULL,NULL,512,1")
Add-MsiTable Media 'DiskId SHORT NOT NULL,LastSequence SHORT NOT NULL,DiskPrompt CHAR(64),Cabinet CHAR(255),VolumeLabel CHAR(32),Source CHAR(72)' @("1,1,NULL,'#elf.cab',NULL,NULL")
Add-MsiTable Shortcut 'Shortcut CHAR(72) NOT NULL,Directory_ CHAR(72) NOT NULL,Name CHAR(128) NOT NULL,Component_ CHAR(72) NOT NULL,Target CHAR(72) NOT NULL,Arguments CHAR(255),Description CHAR(255),Hotkey SHORT,Icon_ CHAR(72),IconIndex SHORT,ShowCmd SHORT,WkDir CHAR(72)' @("'ElfShortcut','ProgramMenuFolder','Elf|Christmas Elf','Elf','Main',NULL,NULL,NULL,NULL,NULL,1,'INSTALLDIR'")
$seq=@("FindRelatedProducts","CostInitialize","FileCost","CostFinalize","InstallValidate","InstallInitialize","RemoveExistingProducts","ProcessComponents","UnpublishFeatures","RemoveShortcuts","RemoveFiles","InstallFiles","CreateShortcuts","RegisterUser","RegisterProduct","PublishFeatures","PublishProduct","InstallFinalize")
$i=0
Add-MsiTable InstallExecuteSequence 'Action CHAR(72) NOT NULL,Condition CHAR(255),Sequence SHORT' ($seq | ForEach-Object { $i+=100; "'$_',NULL,$i" })
$view=$db.OpenView('INSERT INTO '+[char]96+'_Streams'+[char]96+' ('+[char]96+'Name'+[char]96+','+[char]96+'Data'+[char]96+') VALUES (?,?)')
$record=$installer.CreateRecord(2)
$record.StringData(1)='elf.cab'
$record.SetStream(2,$cab)
$view.Execute($record)
$view.Close()
$adminActions=@('CostInitialize','FileCost','CostFinalize','InstallValidate','InstallInitialize','InstallAdminPackage','InstallFiles','InstallFinalize')
$i=0
Add-MsiTable AdminExecuteSequence 'Action CHAR(72) NOT NULL,Condition CHAR(255),Sequence SHORT' ($adminActions | ForEach-Object { $i+=100; "'$_',NULL,$i" })
$db.Commit()



$view=$record=$summary=$db=$installer=$null
[GC]::Collect()
[GC]::WaitForPendingFinalizers()

