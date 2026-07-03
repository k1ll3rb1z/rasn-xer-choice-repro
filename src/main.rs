use rasn::prelude::*;

#[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq)]
pub struct Msg {
    #[rasn(identifier = "messageData")]
    pub message_data: MessageData,
}

#[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq)]
pub struct MessageData {
    #[rasn(size("1..=7"), identifier = "elementIds")]
    pub element_ids: SequenceOf<ElementId>,
    #[rasn(identifier = "constrainedData")]
    pub constrained_data: Option<ConstrainedData>,
}

#[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq)]
#[rasn(choice)]
pub enum ElementId {
    #[rasn(extension_addition, tag(context, 270), identifier = "uM270")]
    UM270(ClearanceTypeRAssignedTime),
}

#[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq)]
pub struct ClearanceTypeRAssignedTime {
    #[rasn(identifier = "clearanceType")]
    pub clearance_type: ClearanceType,
    #[rasn(identifier = "assignedTime")]
    pub assigned_time: AssignedTime,
}

#[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq, Copy)]
#[rasn(enumerated)]
pub enum ClearanceType {
    #[rasn(identifier = "approach")]
    Approach = 0,
}

#[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq)]
#[rasn(delegate)]
pub struct AssignedTime(pub ());

#[derive(AsnType, Debug, Clone, Decode, Encode, PartialEq, Eq)]
pub struct ConstrainedData {
    #[rasn(identifier = "dummy")]
    pub dummy: Option<()>,
}

fn main() {
    let msg = Msg {
        message_data: MessageData {
            element_ids: vec![ElementId::UM270(ClearanceTypeRAssignedTime {
                clearance_type: ClearanceType::Approach,
                assigned_time: AssignedTime(()),
            })],
            constrained_data: None,
        },
    };

    let xer = String::from_utf8(rasn::xer::encode(&msg).expect("XER encode failed"))
        .expect("XER not valid UTF-8");

    println!("{xer}");
}
