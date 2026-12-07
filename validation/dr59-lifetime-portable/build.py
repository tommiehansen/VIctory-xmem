#!/usr/bin/env python3
"""Extract the actual portable lane and relay functions from reviewed revisions."""
import pathlib
import subprocess
import sys
import hashlib

root=pathlib.Path(__file__).resolve().parent
repo=pathlib.Path(sys.argv[1])
out=pathlib.Path(sys.argv[2])
out.mkdir(parents=True,exist_ok=True)
pins={
    "baseline":("8c4e6633098326b94873f86140974306824b0cce","1900b9ad3f0355ea70734a825a0b4cb78fbdf606"),
    "lane":("53b9fba234b53a909a4e57082bc7048be268e3b1","1900b9ad3f0355ea70734a825a0b4cb78fbdf606"),
    "relay":("8c4e6633098326b94873f86140974306824b0cce","cb10132e120c15c9f0c653621ed99045bc428be5"),
    "combined":("53b9fba234b53a909a4e57082bc7048be268e3b1","cb10132e120c15c9f0c653621ed99045bc428be5"),
}
def source(pin,path):
    actual=subprocess.check_output(["git","-C",str(repo),"rev-parse",pin],text=True).strip()
    assert actual==pin,(pin,actual)
    data=subprocess.check_output(["git","-C",str(repo),"show",f"{pin}:{path}"])
    print("SOURCE",pin,path,hashlib.sha256(data).hexdigest(),flush=True)
    return data.decode()
def extract_lane(s):
    a=s.index("use crate::clock::Instant;")
    b=s.index("type Recordings =",a)
    # The generic scheduler has no dependency on either Windows import.
    return s[a:b].replace("use crate::clock::Instant;","").replace("use super::This;","")
def extract_relay(s):
    a=s.index("fn relay_take_into(")
    b=s.index("\n#[cfg(test)]\nfn relay_flight_count",a)
    return s[a:b]
subprocess.run(["g++","-std=c++17","-O2","-fPIE","-c",str(root/"gpu.cpp"),"-o",str(out/"gpu.o")],check=True)
probe=(root/"probe.rs").read_text()
for arm,(lane,relay) in pins.items():
    text=probe.replace("/* LANE_SOURCE */",extract_lane(source(lane,"crates/victory-gpu/src/queue/behind.rs"))).replace("/* RELAY_SOURCE */",extract_relay(source(relay,"crates/victory-gpu/src/host.rs")))
    path=out/(arm+".rs")
    path.write_text(text)
    print("EXTRACTED",arm,hashlib.sha256(path.read_bytes()).hexdigest(),flush=True)
    subprocess.run(["rustc","--edition=2024","-O",str(path),"-o",str(out/arm),"-C",f"link-arg={out/'gpu.o'}","-C","link-arg=-lvulkan","-C","link-arg=-lstdc++"],check=True)
