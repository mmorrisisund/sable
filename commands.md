# Commands
## Render Commands
- Handles/ids pointing to cached gpu resources (geo, mat, pipeline)
- Owns a mesh binding group
- saved into an overall command list that gets passed by reference with frame ctx


## Draw Commands
* Fully baked or resolved commands.  All ids/handles resolved into real gpu resources
  * vertex/index buffers and ranges
  * standard binding groups