import("stdfaust.lib");
process = _,_ :> _ / 2 : fi.fi.crossover3LR4(80, 14000) : _,_,_;