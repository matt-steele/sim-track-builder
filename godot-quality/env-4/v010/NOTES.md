# env-4 (Tropical) v010
Grade fix from the v009 review: exposure -1.75 to -0.75 EV (+1), ambient 0.65, warm sun (1,0.88,0.7), lighter horizon haze and fog (0.66,0.82,0.88), saturation 1.15, contrast 1.05.
Code on this branch: ground shader now gets the waterline from lighting.water.level_m (WaterFeature.apply_waterline), so a sand band shows at the shore (set_waterline was never called before).
Check: grade reads as afternoon not dusk; sand band at the shoreline; road still bright (env-1 owns road texture); line_40 patch/horizon band.
