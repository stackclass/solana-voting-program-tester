// Copyright (c) The StackClass Authors. All rights reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use std::sync::Arc;

use tester::{Case, Definition};

use crate::stages::{advanced_features::*, base::*};

pub fn build() -> Definition {
    Definition {
        executable_name: "your_program.sh".to_string(),
        legacy_executable_name: Some("your_program.sh".to_string()),
        cases: vec![
            // Base Stages
            Case::new("ry1", Arc::new(ry1::test_declare_id)),
            Case::new("ac2", Arc::new(ac2::test_proposal)),
            Case::new("ct3", Arc::new(ct3::test_proposal_context)),
            Case::new("pd4", Arc::new(pd4::test_pda_init)),
            Case::new("dh5", Arc::new(dh5::test_initialize_proposal)),
            Case::new("vc6", Arc::new(vc6::test_vote_context)),
            Case::new("er7", Arc::new(er7::test_error_codes)),
            Case::new("vl8", Arc::new(vl8::test_voting_logic)),
            Case::new("lp9", Arc::new(lp9::test_testing_deploy)),
            // Advanced Features
            Case::new("sc6", Arc::new(sc6::test_time_limits)),
            Case::new("tn7", Arc::new(tn7::test_weighted_voting)),
        ],
        ..Default::default()
    }
}
