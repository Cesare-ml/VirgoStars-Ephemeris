/* EXHIBIT A. Common Public Attribution License Version 1.0.
The contents of this file are subject to the Common Public Attribution License Version 1.0 (the "License"); you may not use this file except in compliance with the License. You may obtain a copy of the License at https://opensource.org/license/CPAL-1.0. The License is based on the Mozilla Public License Version 1.1 but Sections 14 and 15 have been added to cover use of software over a computer network and provide for limited attribution for the Original Developer. In addition, Exhibit A has been modified to be consistent with Exhibit B.

Software distributed under the License is distributed on an "AS IS" basis, WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for the specific language governing rights and limitations under the License.

The Original Code is the original VirgoStars-Ephemeris source code released under CPAL-1.0 by the Initial Developer, excluding third-party programs, data, and other materials licensed separately.

The Original Developer is the Initial Developer.

The Initial Developer of the Original Code is Cesare-ml (VirgoStars project). All portions of the code written by Cesare-ml are Copyright (c) 2026 Cesare-ml. All Rights Reserved.

Contributors retain applicable rights in their own contributions under the terms of this License.

[NOTE: The text of this Exhibit A may differ slightly from the text of the notices in the Source Code files of the Original Code. You should use the text of this Exhibit A rather than the text found in the Original Code Source Code for Your Modifications.]
SPDX-License-Identifier: CPAL-1.0
*/
// Modification (2026-11-28): adapt the repository's fictional DE441 test fixture.
// Based on crates/ephemeris-core/tests/first_sky_synthetic_pipeline.rs; no real ephemeris data.
module.exports = function synthetic() {
  const bytes = Buffer.alloc(3000 * 3);
  bytes.write('JPL Planetary Ephemeris DE441');
  const f64 = (at, x) => bytes.writeDoubleLE(x, at);
  const i32 = (at, x) => bytes.writeInt32LE(x, at);
  const start = 2461344.5, end = start + 32;
  f64(2652, start); f64(2660, end); f64(2668, 32); f64(2688, 81); i32(2840, 441);
  const states = [
    [110e6,100e6,13e6], [90e6,-30e6,8e6], [150e6,1e6,-0.5e6],
    [220e6,80e6,-20e6], [530e6,200e6,20e6], [1100e6,-400e6,100e6],
    [2500e6,800e6,-100e6], [4400e6,-1200e6,300e6], [5000e6,800e6,-200e6],
    [384400,12000,-8000], [0,0,0]
  ];
  states.forEach((xyz, index) => {
    const first = 3 + index * 3, offset = 2696 + index * 12;
    i32(offset, first); i32(offset + 4, 1); i32(offset + 8, 1);
    xyz.forEach((value, axis) => f64(6000 + (first - 1 + axis) * 8, value));
  });
  i32(2844, 373); i32(2848, 1); i32(2852, 1);
  f64(6000, start); f64(6008, end);
  return bytes;
};
