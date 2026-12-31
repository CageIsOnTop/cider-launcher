// The entries of `by_hash::FAR_PLANTS`: data only, read by the code there (which says what
// an entry means); not part of the translator's identity (`crate::sources`): each
// program's cache key takes what applies to it (`crate::emit::rules_for`). Opt-in
// (`LARP_FAR_PLANTS=1`), so no program's stock translation or key depends on it.
&[
    // CS_Slod_BatchCull and its five siblings: the far trees and plants. Each group of 64 threads
    // adds the plants it keeps to its batch's draw arguments (`buffer_atomic_add` on the count),
    // then its first lane alone takes the group off the batch's count of groups still at work, and
    // the group that was the last one packs the counts (plants, by 16, to instances). On the
    // console the group is one wave: every lane's adds come before the first lane's. In two host
    // waves of 32 the first half could take the group off while the second still had plants to add:
    // counts were packed too early and up to 16 plants of a batch went missing for a frame (about
    // 1 frame in 12 for a batch watched, 0 in 1064 with the halves waiting). `s_barrier` where the
    // halves meet: before the first lane's branch, in the room of the wait before `ds_write_b32`
    // (which the translation drops), and in place of `s_waitcnt_vscnt` before the result is read.
    // From manupa14's pull request 571 of larp-more-better, by way of VIctory Suspect 3.2.2
    // (GPL-3.0-or-later).
    // CS_Slod_BatchCull (1c4b3c0547e3e6fa).
    Code {
        len: 21376,
        fnv: 0x0d55_91d8_3a5a_8bcb,
        from: 0x4ee8,
        to: 0x4f1c,
        every_host: false,
        words: &[
            0xBF8A_0000, // s_barrier
            0xBE86_2400, // s_and_saveexec_b64 s[6:7], s[0:1]
            0xBF88_000C, // s_cbranch_execz to +0x3c
            0xF408_0002, // s_load_dwordx4 s[0:3], s[4:5], 0x001720
            0xFA00_1720,
            0x8108_1F1B, // s_add_i32 s8, s27, s31
            0x7E02_02C1, // v_mov_b32 v1, -1
            0x9308_9408, // s_mul_i32 s8, s8, 20
            0x7E04_0280, // v_mov_b32 v2, 0
            0x8108_5108, // s_add_i32 s8, s8, s81
            0xBF8C_C07F, // s_waitcnt lgkmcnt(0)
            0xE0C8_4000, // buffer_atomic_add v1, v0, s[0:3], s8 glc
            0x0800_0100,
        ],
    },
    Code {
        len: 21376,
        fnv: 0x0d55_91d8_3a5a_8bcb,
        from: 0x4f30,
        to: 0x4f34,
        every_host: false,
        words: &[0xBF8A_0000], // s_barrier
    },
    // CS_Slod_BatchCull_ImposterOnly (651c3e09492461e5).
    Code {
        len: 11136,
        fnv: 0x0454_e1ad_b35e_9aac,
        from: 0x26c8,
        to: 0x26fc,
        every_host: false,
        words: &[
            0xBF8A_0000, // s_barrier
            0xBE86_2400, // s_and_saveexec_b64 s[6:7], s[0:1]
            0xBF88_000C, // s_cbranch_execz to +0x3c
            0xF408_0002, // s_load_dwordx4 s[0:3], s[4:5], 0x001720
            0xFA00_1720,
            0x8108_2723, // s_add_i32 s8, s35, s39
            0x7E02_02C1, // v_mov_b32 v1, -1
            0x9308_9408, // s_mul_i32 s8, s8, 20
            0x7E04_0280, // v_mov_b32 v2, 0
            0x8108_4A08, // s_add_i32 s8, s8, s74
            0xBF8C_C07F, // s_waitcnt lgkmcnt(0)
            0xE0C8_4000, // buffer_atomic_add v1, v0, s[0:3], s8 glc
            0x0800_0100,
        ],
    },
    Code {
        len: 11136,
        fnv: 0x0454_e1ad_b35e_9aac,
        from: 0x2710,
        to: 0x2714,
        every_host: false,
        words: &[0xBF8A_0000], // s_barrier
    },
    // CS_Slod_BatchCullReflect (038bdace6570bb21).
    Code {
        len: 8832,
        fnv: 0x3038_4946_b5c4_c819,
        from: 0x1e74,
        to: 0x1e9c,
        every_host: false,
        words: &[
            0xBF8A_0000, // s_barrier
            0xBE80_2400, // s_and_saveexec_b64 s[0:1], s[0:1]
            0xBF88_0009, // s_cbranch_execz to +0x30
            0x8102_563B, // s_add_i32 s2, s59, s86
            0x7E02_02C1, // v_mov_b32 v1, -1
            0x9302_9402, // s_mul_i32 s2, s2, 20
            0x7E04_0280, // v_mov_b32 v2, 0
            0x8102_4002, // s_add_i32 s2, s2, s64
            0xE0C8_4000, // buffer_atomic_add v1, v0, s[12:15], s2 glc
            0x0203_0100,
        ],
    },
    Code {
        len: 8832,
        fnv: 0x3038_4946_b5c4_c819,
        from: 0x1eb0,
        to: 0x1eb4,
        every_host: false,
        words: &[0xBF8A_0000], // s_barrier
    },
    // CS_Slod_BatchNoCull (508bd37c5156bbe2).
    Code {
        len: 8832,
        fnv: 0x9b23_a084_7bc3_2624,
        from: 0x1e74,
        to: 0x1e9c,
        every_host: false,
        words: &[
            0xBF8A_0000, // s_barrier
            0xBE80_2400, // s_and_saveexec_b64 s[0:1], s[0:1]
            0xBF88_0009, // s_cbranch_execz to +0x30
            0x8102_563B, // s_add_i32 s2, s59, s86
            0x7E02_02C1, // v_mov_b32 v1, -1
            0x9302_9402, // s_mul_i32 s2, s2, 20
            0x7E04_0280, // v_mov_b32 v2, 0
            0x8102_4002, // s_add_i32 s2, s2, s64
            0xE0C8_4000, // buffer_atomic_add v1, v0, s[12:15], s2 glc
            0x0203_0100,
        ],
    },
    Code {
        len: 8832,
        fnv: 0x9b23_a084_7bc3_2624,
        from: 0x1eb0,
        to: 0x1eb4,
        every_host: false,
        words: &[0xBF8A_0000], // s_barrier
    },
    // CS_Slod_BatchCull_ValidateInst (a80875c42562d595).
    Code {
        len: 19584,
        fnv: 0x3f88_2082_9385_7e16,
        from: 0x4808,
        to: 0x483c,
        every_host: false,
        words: &[
            0xBF8A_0000, // s_barrier
            0xBE86_2400, // s_and_saveexec_b64 s[6:7], s[0:1]
            0xBF88_000C, // s_cbranch_execz to +0x3c
            0xF408_0002, // s_load_dwordx4 s[0:3], s[4:5], 0x001720
            0xFA00_1720,
            0x8108_1F1B, // s_add_i32 s8, s27, s31
            0x7E02_02C1, // v_mov_b32 v1, -1
            0x9308_9408, // s_mul_i32 s8, s8, 20
            0x7E04_0280, // v_mov_b32 v2, 0
            0x8108_5308, // s_add_i32 s8, s8, s83
            0xBF8C_C07F, // s_waitcnt lgkmcnt(0)
            0xE0C8_4000, // buffer_atomic_add v1, v0, s[0:3], s8 glc
            0x0800_0100,
        ],
    },
    Code {
        len: 19584,
        fnv: 0x3f88_2082_9385_7e16,
        from: 0x4850,
        to: 0x4854,
        every_host: false,
        words: &[0xBF8A_0000], // s_barrier
    },
    // CS_Slod_BatchCull_ValidateInstInv (67988243e32ad516).
    Code {
        len: 19584,
        fnv: 0xf37f_3f88_02d6_64ce,
        from: 0x4800,
        to: 0x4834,
        every_host: false,
        words: &[
            0xBF8A_0000, // s_barrier
            0xBE86_2400, // s_and_saveexec_b64 s[6:7], s[0:1]
            0xBF88_000C, // s_cbranch_execz to +0x3c
            0xF408_0002, // s_load_dwordx4 s[0:3], s[4:5], 0x001720
            0xFA00_1720,
            0x8108_1F1B, // s_add_i32 s8, s27, s31
            0x7E02_02C1, // v_mov_b32 v1, -1
            0x9308_9408, // s_mul_i32 s8, s8, 20
            0x7E04_0280, // v_mov_b32 v2, 0
            0x8108_5308, // s_add_i32 s8, s8, s83
            0xBF8C_C07F, // s_waitcnt lgkmcnt(0)
            0xE0C8_4000, // buffer_atomic_add v1, v0, s[0:3], s8 glc
            0x0800_0100,
        ],
    },
    Code {
        len: 19584,
        fnv: 0xf37f_3f88_02d6_64ce,
        from: 0x4848,
        to: 0x484c,
        every_host: false,
        words: &[0xBF8A_0000], // s_barrier
    },
]
