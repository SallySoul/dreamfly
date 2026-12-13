# The first proposal: an MVP of both deliverables (owner, 2026-12-12)

The owner's request, as given.

> Merged. I would like the first proposal to get us an MVP of both deliverables.
>
> * I would like the first step (or two?) to gather references and creating an annotated `references.tex` file.
> * I would like documentation in the code to also include links back to the relevant resources we cite in the paper.
> * In both `ernst` and `SALTAR` we have both a long form  and a short form shard for each topic. We write the long form first (think more like thesis writing), and short form we write after thats suitable for conference submission. I would like to keep that here, and it should be accounted for in the proposal.
> * But we can do the writing after the application is working.
> * I imagine we can have one step just to setup the rust application with WGPU and EGUI.
>
> For both the application and the research, there are two shadertoy examples that are the reference implementations for what I would like:
>
> * https://www.shadertoy.com/view/tcS3WD
> * https://www.shadertoy.com/view/4ttSWf
>
> More generally, I would like the research to explore the techniques for procedural sculpting that are described by Inigo Quilez (https://iquilezles.org)
> Our landscape should lean more towards the first one, snow capped peaks, german dark forrest vibes in the valleys. Maybe some rivers too?
>
> I would like the application to run stable at least 30fps, so we may have to sacrifice some complexity to meet that goal. I want the window to render the view of a camera flying forward through a procedural landscape like in those shader toy examples. The user can use the mouse to influence whether the camera veers left or right, but we can choose the camera height.
>
> I would like the MVP to include and egui panel for settings. For the MVP we just have a camera speed slider.

Added while the proposal was drafted: "I can grab screen shots from shader
toy if that would help." (Shadertoy refused automated access, 403 behind
a Cloudflare check, 2026-12-12.)
