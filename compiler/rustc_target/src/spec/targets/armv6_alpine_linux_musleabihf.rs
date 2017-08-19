use crate::spec::{LinkSelfContainedDefault, Target};

pub(crate) fn target() -> Target {
    let mut base = super::arm_unknown_linux_musleabihf::target();

    base.pre_link_objects_self_contained = Default::default();
    base.post_link_objects_self_contained = Default::default();
    base.link_self_contained = LinkSelfContainedDefault::False;

    base.llvm_target = "armv6-alpine-linux-musleabihf".into();
    base.options.vendor = "alpine".into();
    base.options.crt_static_default = false;
    base.options.static_position_independent_executables = true;
    base.options.need_rpath = true;

    base
}
