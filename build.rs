//! Embute nome, versão e manifesto nos executáveis. Além de aparecer nas
//! Propriedades do arquivo, o `asInvoker` impede o Windows de pedir admin só
//! porque o nome do programa contém "setup".

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut recurso = winresource::WindowsResource::new();
    recurso
        .set("ProductName", "Iker Setup")
        .set("FileDescription", "Iker Setup")
        .set("CompanyName", "Iker Brandão")
        .set_language(0x0416)
        .set_manifest(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security><requestedPrivileges>
      <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
    </requestedPrivileges></security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application><supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/></application>
  </compatibility>
</assembly>"#,
        );
    recurso.compile().expect("falha ao embutir os recursos do Windows");
}
