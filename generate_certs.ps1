$cert = New-SelfSignedCertificate -DnsName "localhost", "cortel.io" -CertStoreLocation "Cert:\CurrentUser\My" -FriendlyName "Cortel SMTP Dev"
$pwd = ConvertTo-SecureString -String "password" -Force -AsPlainText
Export-PfxCertificate -Cert $cert -FilePath "cortel-server/assets/cert.pfx" -Password $pwd
