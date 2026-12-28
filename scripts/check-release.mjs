import {readFileSync} from "node:fs"
import {strict as assert} from "node:assert"
const read = file => readFileSync(new URL("../"+file,import.meta.url),"utf8")
const {version} = JSON.parse(read("package.json"))
for(const file of ["apps/desktop/package.json","apps/desktop/src-tauri/tauri.conf.json"]){
  assert.equal(JSON.parse(read(file)).version,version,file)
}
assert.equal(read("Cargo.toml").match(/^version = "([^"]+)"/m)?.[1],version,"Cargo workspace")
if(process.env.GITHUB_REF_TYPE==="tag")assert.equal(process.env.GITHUB_REF_NAME,"v"+version,"Release tag")
const notes=read("docs/releases/v"+version+".md")
assert.ok(notes.includes(version),"Missing version in release notes")
if(process.env.GITHUB_OUTPUT){
  const {appendFileSync}=await import("node:fs")
  assert.ok(!notes.includes("END_ZODYARK_NOTES"))
  appendFileSync(process.env.GITHUB_OUTPUT,"body<<END_ZODYARK_NOTES\n"+notes+"\nEND_ZODYARK_NOTES\n")
}
console.log("Verified Zodyark",version)
