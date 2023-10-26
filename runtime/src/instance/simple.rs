// Copyright (C) 2023 韩朴宇.  All rights reserved.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! 本模块提供一个简化版本的Instance
//!
//! # 缺失的功能
//!
//! 1. 本模块不支持导入如下类型
//!
//! * 全局对象Global
//! * 表Table
//! * 内存Memory
//! * 未在aot compiler中定义为direct import的函数Func
//!
//! 2. 本模块不需要指定导入项
//! 3. 本模块不支持调用未知签名的函数

/// Simple Instance don't import any memory/global/table
pub struct Instance {}

impl Instance {
    pub fn exports(&self) -> () {}

    pub fn get_export(&self, name: &str) -> () {}

    pub fn get_typed_func(&self, name: &str) -> Option<()> {
        None
    }

    pub fn get_memory(&self, name: &str) -> Option<()> {
        None
    }

    pub fn get_global(&self, name: &str) -> Option<()> {
        None
    }

    pub fn get_table(&self, name: &str) -> Option<()> {
        None
    }
}
