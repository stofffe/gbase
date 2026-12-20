[] ui 2
    [] interaction
        [] dont pass interaction in draw with children
        [] text box
        [] floating windows
        [] scrolling
        [] rename hot to hovered?
        [] unit test interaction
        [x] id collisions
        [x] button
        [x] slider
        [x] override hot/active
    [] evaluate builder vs element (interaction?)
    [] swapping fonts?
    [] layout
        [] hash ids using parent/siblings
        [] many element in root doesnt work, slider + text
        [] text 
            [] alignmetn
            [] fit in both axis
        [] add min_content version of Fit?
        [] margin?
        [] borders
        [/] min > max what happens? (assert for now)
    [/] use different width/heights x/y padding and so on for tests
        [x] alignment
    [x] state persistant state that prunes by checking some frame index
        [x] hover animation
    [x] rounded borders
        [x] single value
        [x] per corner
        [x] graphics
        [x] interaction (decided not to)
    [x] add tests for layout 
    [x] figure out when to use min/max/preferred/final width
    [x] test padding
    [x] alignment
    [x] apply override in grow/shrink
    [x] make position pass handle axis 
    [x] test on override max
    [x] test on override min
    [x] grow elements that dont have space to grow but have min size
    [x] fix shrink to act more like grow
    [x] make content size and pos act the same (helper or field)
    [x] draw and draw with children on the builders?
    [x] use shared function with indexing for x/y, maybe make all fields vectors as well to support this, such as width...
    [x] add text wrapping stage 
    [x] add text rending (with kerning)

whatevs
[x] add option to hide nested handles
[x] errors in asset tree view
[x] load time in asset tree view
[x] combine native and wasm task runners?
[] preload all boudning boxes? does it matter much?
[] show settings in debug graph
[] show box error in debug graph
[x] special debug feature flags
[] archandle instead of arc in storage?
[] cycle detecion
[] fix clear handle
[] task and asset cancellation?
[] maybe have more states on getasset result, like depency failed?
[] rename builder with cache build_cached
[] need to clean up dep graph when reload changes stuff (stuff that doesnt depend anymore)
[] unused meshes in mesh example (xcode debug)
[] release mode perf NOTE: wait for custom features
[] dont set debug names?
[] investigate if asset cache can be put in ctx
[] put image crate behind feature flag
[] create debug mode feature flag instead of checking if not wasm
[] move egui from core to utils (when objc2 changes are merged into winit)
[] fix all asset paths in examples
[] fix hot reload looping if fps is low
[] (asset + builder caching) for render types?
[] finish ui
[] go over pub and pub(crate)
[] have default clear color if no render commands are sent (stop pink flashing)
[x] asset loaders fn without settings (default settings)
[x] move derived asset validation to ext
[x] manual reloading requires watch, not good
[x] remove run being async
[] explore drop on commandencoder to not miss submitting
[] look into scale factor dpi
[] feature based derives? #\[cfg_attr = "serde", derive(...)\]
[] helper crate with re exported macros
[] add ability to choose gamma corrected or not on surface (currently always choose gamma corrected (srgb))
[] make format of frambuffer a generic thing
[] make format and or dimension of texture a generic thing
[] custom offset instance buffers
[] file system with caching for READ ONLY buffers/textures
[] make buffer usage more uniform
[] make screen view a buffer
[] look into submitting all command encoders at once (probably fine without)
[] add sinlge pixel images + full screen quad as cached stuff in context?
[] rework deferred
[] pbr renderer not caching textures? 
[] learn about mip mapping
[] fix super-debug mode (hot reload, asset reload) which is not available for wasm
    #[cfg(all(feature = "super-debug", target_arch = "wasm32"))]
    compile_error!("The 'super-debug' feature is not supported on wasm32");
[] remove all asset convert unwraps in renderers
[] convert all util and core to use include_bytes!()
[] remove framebuffers and replace with normal textures?
[] look into removing builder pattern from buffers (look at bevy_render/src/uniform_buffer.rs)
[] use single buffer for multiple vertex attributes?
[] tracing doesnt work in new() for hot reload
[] move more things to FxHasher?
    [x] asset cache
    [x] render cache
    [] input?
[] use more references for asset handles, vectors etc
[] make camera matrices cached
[] remove unecessary features from crates
[] have window_event and device_event callbacks which can consume the events
[x] move collisions to utils?
[x] make all functions in callback trait required || check which functions are defined and only load those to hot reload
[x] fix new web build support in examples folder
[x] put hot reload specific imports behind feature flag
[x] change all helper/core filesystem loads to load_b/s?
[x] add view, proj, view_proj + all inverse to camera uniform
[x] pass new size in resize callback /  remove it completely and only use render::resized(ctx) kinda thing
[x] remove texture caching
[x] 2d sphere collision
[x] sprite transforms
[x] random wrapper (hash/rand)
[x] add gamma correction by default?
[x] hot_reload callback?
[x] upgrade to wgpu 24
[x] remove average fps from time module?
[x] add proper BRDF to pbr
[x] encase storage buffers instead of bytemuck
[x] extend camera to support non aspect ratio shapes
[x] merge update and render callbacks
[x] add HDR?
[x] move hot reload dll callback into Callbacks
[x] fix mesh example
[x] convert notify to notify debounce for reload
[x] new glb loader
[/] catch wgpu panics
[x] shaders
[] bindgroups
[] pipelines
...
[/] fix logging not working in dlls
- have to call init logging in hot reload callback
[] allocations
    [] use arenas for CPU
    [] use arenas for GPU
[] hot reload
    [x] add cleanup of reloaded dlls (maybe as you run or on startup?)
[] egui
    [] fix dll on mac
    [?] make egui part of ctx and let user decide when stuff is rendererd
    [x] add egui flag to engine
    [x] move egui from ctx to app
[] shadows
    [] fade out when reaching limit
    [] pcss
    [x] frustum culling for light cameras
    [x] remove non comparison sampler from mesh.wgsl
    [x] frustum fitting
    [x] cascades
    [x] look into depth bias state 
    [x] check if you actually wanna saturate the pixel or just return non shaded
    [x] compare front+back+bias vs only back faces
[] assets 
    [x] make audio an asset
    [] garbage collect old handles
    [x] make convert only run once if it fails
    [] make non loading separate type without unwrap
    [] add imports to shaders
    [] add sub model loading, file.glft#node1
    [] check if asset waiting queus up work (like in pbr)?
    [] make uniform/storage/mesh (vertex) grow dynamically?
    [x] allow load to error?
    [] reintroduce pixel cache
    [x] font
    [/] add gltf loader
        [x] load gltf
        [x] cache duplicate meshes and materials
        [] add required attributes as param?
    [x] load and insert builders on cache
    [x] remove typeid from asset handle, store it as tuple where needed
    [x] mesh lod loading 
    [x] look into putting assets in app and not context
[] bloom
    [] move pixel cache to ctx
    [] add temp buffer creation stuff, pooling
    [] replace extract with karis
    [] combine last upsample and combine shaders
    [] add threshold/blur radius params
    [] use single triangle (https://wallisc.github.io/rendering/2021/04/18/Fullscreen-Pass.html)

[] profiling
    [] remove custom cpu profiling and use tracing_tracy only?
    [] connect cpu and/or gpu to tracing?
    [] separate gpu and cpu profiling?
    [] tracy doesnt work with hot reload (probably fine)
    [x] cpu with mutex?
    [x] put profiling in ctx
    [x] async timestamp query readback?
    [x] tracing
        [x] tracing wasm
        [x] tracy
        [x] tracy_client gpu

[] remove vsync, log level, (asset path) from init_ctx()
    some are needed for wasm (log level)

[] gltf
    [x] use same texture if metal/rough and occlusion use the same
    [x] have list of required attr and add/remove if necessary
    [] auto generate
        [] normals
        [] tangents
        [x] color

[] post processing
    [] bloom
    [] tonemapping
    [] gaussian blur is most up to date, copy to all other
    [] combine full screen post processing into one with uniform args
    [] modify framebuffer from main and automatically apply gamma correction if needed (only necessary if format does not support srgb)
    [] pingpong frambuffer for post processing

[x] flappy bird
    [x] rotate bird
    [x] sound
    [x] circle collisions
    [x] highscore
    [x] use entites

[] clouds
    [x] ray box intersection
    [x] light march
    [x] add colored clouds / light
    [x] octave scattering
    [x] blue noise
    [x] animate with time
    [x] write screen pixels to png
    [x] change resolution
    [x] blur 
    [/] powder effect
        - adding it instead of multiplying
    [] directional light instead of point light
    [] temporal? 

[] gizmos
    [/] only create unit shapes and apply transform
        - currently taking radius and stuff into account

[] UI
    [x] implement axis
    [x] padding
    [x] margin
    [x] gap
    [x] fit content
    [x] use width and height for sizing instead?
    [x] child alignment
    [x] use pixels instead of [0,1]
    [x] sliders input boxes
    [x] text based size 
    [] padding on textsize?
    [] solve violations
    [] text alignment
    [] bring back UiID
    [] text input boxes
    [] number input boxes
    [] scroll
    [] 4-way padding/margin?
    [] min/max size for elements?
    [] rounded corners
    [] (){} weird sizes

MPM
    [x] implement fixed time step
links
https://www.sci.utah.edu/publications/Sol2021b/CH0003%20pre-proof-without-videos.pdf
https://www.math.ucla.edu/~cffjiang/research/mpmcourse/mpmcourse.pdf
https://nialltl.neocities.org/articles/mpm_guide

[] example template
    [] toml
    [] soft link assets
    [] index
    [] makefile

Hot reload command:
    nmap <c-p> <cmd>silent exec "! cd examples/FOLDER && make hot_reload_compile"<cr
    nmap <leader>b <cmd>silent exec "! cd examples/FOLDER && make hot_reload_compile"<cr

Links
Shadow mapping: https://web.archive.org/web/20230210095515/http://the-witness.net/news/2013/09/shadow-mapping-summary-part-1/
Clay: https://youtu.be/DYWTw19_8r4?si=BgJYoPEBPdVntybD
