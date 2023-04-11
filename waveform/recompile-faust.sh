#!/bin/bash
faust -a faust_architecture.rs -lang rust dsp/crossover.dsp -cn CrossoverFaust > src/crossover.rs
