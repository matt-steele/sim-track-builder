# env-3 Forest v013
- look.ground.shader_classes [terrain, grass] (common): main land and verges now take the ground shader. Rendered: with the lawn texture this is lime, so tint is darkened to 0.42/0.46/0.27 (olive green).
- Ambient bounce neutral (ambient_color 0.5/0.55/0.55, sky contribution 0.6): the warm bounce on top of common's road warm bias made the road brown. Road is still brown in cloud render even with neutral ambient and no ground tint: it is common's road detail warm bias (env-1), not env-3 data.
- Fly-through dip (v012 review: GPU bound, samples 100-250, needs ~0.8 ms): shadow_distance 70 -> 50, instance_cull 280 -> 230. If still 131, thin canopy cards in that stretch.
