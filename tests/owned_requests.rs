use as2mca_api::requests::{self, owned};
use quick_xml::{de, se};
use rstest::rstest;

#[path = "common/xml.rs"]
mod xml;

#[rstest]
#[case("ViewDataGet", false)]
#[case("ViewDataGetCancelable", false)]
#[case("ViewDataCountGet", false)]
#[case("ViewDataCountGetCancelable", false)]
#[case("ViewDataStatisticsOnColumnGet", false)]
#[case("ViewDataStatisticsOnColumnGetCancelable", false)]
#[case("ViewDataSumColumnsGet", true)]
#[case("ViewDataSumColumnsGetCancelable", true)]
fn view_data_requests_round_trip_referencing_filter(#[case] command: &str, #[case] nested: bool) {
  let attributes = if matches!(command, "ViewDataGet" | "ViewDataGetCancelable") {
    r#" SessionID="s" ViewShortName="v" ClassID="c" Hint="FIRST_ROWS" AllowTimestampMilliseconds="true""#
  } else {
    r#" SessionID="s" ViewShortName="v" ClassID="c""#
  };
  for filter in [
    "",
    "<ReferencingFilter/>",
    concat!(
      r#"<ReferencingFilter ReferencingObjectID="9000000000">"#,
      r#"<ReferencingColumn Name="C_1"/><ReferencingColumn Name="A &amp; B"/><ReferencingColumn/>"#,
      "</ReferencingFilter>",
    ),
  ] {
    let children = if nested {
      format!("<Filter>{filter}</Filter>")
    } else {
      filter.to_owned()
    };
    let expected = format!("<Request><{command}{attributes}>{children}</{command}></Request>");
    let request: owned::Request = de::from_str(&expected).unwrap();
    let borrowed = request.as_borrowed();
    xml::assert_xml_eq(&se::to_string(&borrowed).unwrap(), &expected);
    assert_eq!(borrowed.into_owned(), request);
  }
}

#[test]
fn object_history_requests_preserve_omitted_attributes() {
  for input in [
    r"<Request><ObjectStatesHistoryGet/></Request>",
    r#"<Request><ObjectValuesHistoryGet Qual="A &amp; B"/></Request>"#,
  ] {
    let request: owned::Request = de::from_str(input).unwrap();
    xml::assert_xml_eq(&se::to_string(&request).unwrap(), input);
    xml::assert_xml_eq(&se::to_string(&request.as_borrowed()).unwrap(), input);
  }
}

#[test]
fn reads_owned_request_from_reader_and_borrows_decoded_string() {
  let xml = r#"<Request><SystemServerVersionGet SessionID="A &amp; B"/></Request>"#;
  let request: owned::Request = de::from_reader(xml.as_bytes()).unwrap();
  let owned::RequestBody::SystemServerVersionGet(command) = &request.body else {
    panic!("expected SystemServerVersionGet");
  };

  let borrowed: requests::SystemServerVersionGet<'_> = command.as_borrowed();
  assert_eq!(borrowed.session_id, "A & B");
  assert_eq!(borrowed.session_id.as_ptr(), command.session_id.as_ptr());
  xml::assert_xml_eq(&se::to_string(&request).unwrap(), xml);
  xml::assert_xml_eq(&se::to_string(&request.as_borrowed()).unwrap(), xml);
}

#[test]
fn client_request_still_deserializes_borrowed_attributes() {
  let xml = r#"<EmbeddedInteractionPost SessionID="s" Request="refresh"/>"#;
  let request: requests::EmbeddedInteractionPost<'_> = de::from_str(xml).unwrap();
  assert_eq!(request.session_id, "s");
  assert_eq!(request.request, Some("refresh"));
}

#[test]
fn borrows_class_and_object_lists_for_client_serialization() {
  let xml = r#"<ClassesGet SessionID="s"><ClassInfo ClassID="ONE"/><ClassInfo ClassID="TWO"/></ClassesGet>"#;
  let classes: owned::ClassesGet = de::from_str(xml).unwrap();
  let borrowed: requests::ClassesGet<'_> = classes.as_borrowed();
  assert_eq!(borrowed.class_info[1].class_id, "TWO");
  assert_eq!(
    borrowed.class_info[1].class_id.as_ptr(),
    classes.class_info[1].class_id.as_ptr()
  );
  xml::assert_xml_eq(&se::to_string(&borrowed).unwrap(), xml);

  let xml = r#"<ObjectsLock SessionID="s"><Object ID="7" ClassID="ONE"/></ObjectsLock>"#;
  let objects: owned::ObjectsLock = de::from_str(xml).unwrap();
  let borrowed: requests::ObjectsLock<'_> = objects.as_borrowed();
  xml::assert_xml_eq(&se::to_string(&borrowed).unwrap(), xml);

  let empty: owned::ClassesGet = de::from_str(r#"<ClassesGet SessionID="s"/>"#).unwrap();
  assert_eq!(empty.class_info, []);
  xml::assert_xml_eq(
    &se::to_string(&empty.as_borrowed()).unwrap(),
    r#"<ClassesGet SessionID="s"/>"#,
  );
}

#[test]
fn preserves_plp_variants_with_identical_attributes() {
  let xml = concat!(
    r#"<MethodExecute SessionID="s" MethodID="9" DoCommit="true" OptimizedGridUpdates="false">"#,
    r#"<ControlsStates/><PLPCallParameters><PLPCallParameter>"#,
    r#"<TargetPLPCallItem><PLPVariable MethodID="4" Name="Item"/></TargetPLPCallItem>"#,
    r#"<SourcePLPCallItem><PLPParameter MethodID="4" Name="Item"/></SourcePLPCallItem>"#,
    r#"</PLPCallParameter></PLPCallParameters></MethodExecute>"#,
  );
  let request: owned::MethodExecute = de::from_str(xml).unwrap();
  let param = &request.plpcall_parameters[0];
  assert!(matches!(param.target.as_slice(), [owned::PLPEntity::PLPVariable(_)]));
  assert!(matches!(param.source.as_slice(), [owned::PLPEntity::PLPParameter(_)]));
  xml::assert_xml_eq(&se::to_string(&request).unwrap(), xml);
  xml::assert_xml_eq(&se::to_string(&request.as_borrowed()).unwrap(), xml);
}

#[test]
fn reads_nested_filters_and_preserves_their_xml_names() {
  let xml = concat!(
    r#"<ViewDataCountGetCancelable SessionID="s" ViewShortName="v" ClassID="c">"#,
    r#"<ClassFilter><ClassInfo ClassID="c"/></ClassFilter>"#,
    r#"<UserFilter><AND><SimpleFilter ColumnName="C" Operator="="/><OR>"#,
    r#"<CaseInsensitiveFilter ColumnName="C" Operator="=" Value="A &amp; B"/>"#,
    r#"</OR></AND></UserFilter></ViewDataCountGetCancelable>"#,
  );
  let request: owned::ViewDataCountGetCancelable = de::from_str(xml).unwrap();
  let borrowed: requests::ViewDataCountGetCancelable<'_> = request.as_borrowed();
  assert!(borrowed.class_filter.is_some());
  xml::assert_xml_eq(&se::to_string(&borrowed).unwrap(), xml);
}

#[test]
fn column_statistics_request_preserves_supported_filters() {
  let xml = r#"<Request><ViewDataStatisticsOnColumnGet SessionID="s" ViewShortName="v"
    ColumnName="C_1" Precision="2" UseArchiveView="true" ClassID="c">
    <CollectionFilter CollectionID="A &amp; B"/>
    <ObjectFilter ObjectID="7"/>
    <ClassFilter><ClassInfo ClassID="c"/></ClassFilter>
    <UserFilter><AND><SimpleFilter ColumnName="C_1" Operator="=" Value="1"/></AND></UserFilter>
    <AdditionalFilterBind Clause="C_1 &gt; 0"/>
  </ViewDataStatisticsOnColumnGet></Request>"#;
  let request: owned::Request = de::from_str(xml).unwrap();
  let borrowed = request.as_borrowed();

  xml::assert_xml_eq(&se::to_string(&borrowed).unwrap(), xml);
  assert_eq!(borrowed.into_owned(), request);
}

#[test]
fn column_statistics_request_rejects_unsupported_filters() {
  let xml = r#"<Request><ViewDataStatisticsOnColumnGet>
    <DynamicFilter Clause="1=0"/>
  </ViewDataStatisticsOnColumnGet></Request>"#;
  assert!(de::from_str::<owned::Request>(xml).is_err());
}

#[test]
fn sum_columns_requests_preserve_nested_filters_and_column_lists() {
  for command in ["ViewDataSumColumnsGet", "ViewDataSumColumnsGetCancelable"] {
    let xml = format!(
      r#"<Request><{command} SessionID="s" ViewShortName="v" ClassID="c" UseArchiveView="true">
        <Filter SessionID="s"><CollectionFilter CollectionID="A &amp; B"/></Filter>
        <SumColumns><SumColumn NameInView="C_1"/><SumColumn NameInView="C_2" Precision="0"/></SumColumns>
        <GroupColumns/>
      </{command}></Request>"#,
    );
    let request: owned::Request = de::from_str(&xml).unwrap();
    let borrowed = request.as_borrowed();

    xml::assert_xml_eq(&se::to_string(&borrowed).unwrap(), &xml);
    assert_eq!(borrowed.into_owned(), request);
  }
}

#[test]
fn sum_columns_requests_preserve_omitted_attributes() {
  for xml in [
    "<Request><ViewDataSumColumnsGet/></Request>",
    "<Request><ViewDataSumColumnsGetCancelable/></Request>",
  ] {
    let request: owned::Request = de::from_str(xml).unwrap();
    xml::assert_xml_eq(&se::to_string(&request.as_borrowed()).unwrap(), xml);
  }
}

#[test]
fn sum_columns_requests_reject_unsupported_view_filters() {
  let xml = r#"<Request><ViewDataSumColumnsGet SessionID="s" ViewShortName="v" ClassID="c">
    <Filter><DynamicFilter Clause="1=0"/></Filter>
  </ViewDataSumColumnsGet></Request>"#;
  assert!(de::from_str::<owned::Request>(xml).is_err());
}

#[test]
fn preserves_round_and_date_filters_through_owned_and_borrowed_xml() {
  let xml = concat!(
    r#"<Request><ViewDataGetCancelable SessionID="s" ViewShortName="v" ClassID="c" Hint="FIRST_ROWS" AllowTimestampMilliseconds="true">"#,
    r#"<UserFilter><AND><RoundFilter ColumnName="C_1" Operator="&gt;=" Value="1.25" Precision="2"/><OR>"#,
    r#"<DateFilter ColumnName="C_2" Operator="=" Value="2026-01-01" Format="YYYY-MM-DD"/>"#,
    r#"<RoundFilter ColumnName="C_1" Operator="IS NULL"/><DateFilter ColumnName="C_2" Operator="IS NULL"/>"#,
    r#"</OR></AND></UserFilter></ViewDataGetCancelable></Request>"#,
  );
  let request: owned::Request = de::from_str(xml).unwrap();
  let borrowed = request.as_borrowed();

  assert_eq!(borrowed.clone().into_owned(), request);
  xml::assert_xml_eq(&se::to_string(&request).unwrap(), xml);
  xml::assert_xml_eq(&se::to_string(&borrowed).unwrap(), xml);
}

#[test]
fn reads_empty_and_multi_class_filters() {
  for children in ["", r#"<ClassInfo ClassID="a"/><ClassInfo ClassID="b"/>"#] {
    let xml = format!("<ClassFilter>{children}</ClassFilter>");
    let filter: owned::ClassFilter = de::from_str(&xml).unwrap();
    let borrowed = filter.as_borrowed();
    xml::assert_xml_eq(&se::to_string(&borrowed).unwrap(), &xml);
  }
}

#[test]
fn does_not_treat_unknown_list_elements_as_request_data() {
  let xml = r#"<ObjectsLock SessionID="s"><Bogus ID="42" ClassID="c"/></ObjectsLock>"#;
  let objects: owned::ObjectsLock = de::from_str(xml).unwrap();
  assert_eq!(objects.objects, []);

  let xml = r#"<ClassesGet SessionID="s"><Bogus ClassID="c"/></ClassesGet>"#;
  let classes: owned::ClassesGet = de::from_str(xml).unwrap();
  assert_eq!(classes.class_info, []);

  let xml = concat!(
    r#"<MethodExecute SessionID="s" MethodID="9" DoCommit="true" OptimizedGridUpdates="false">"#,
    r#"<ControlsStates><Bogus ID="7" Value="bad"/></ControlsStates>"#,
    r#"<PLPCallParameters><Bogus/></PLPCallParameters></MethodExecute>"#,
  );
  let request: owned::MethodExecute = de::from_str(xml).unwrap();
  assert_eq!(request.controls_states, []);
  assert_eq!(request.plpcall_parameters, []);
}

#[test]
fn reads_comma_separated_ids_and_borrows_the_same_buffer() {
  let xml = r#"<MethodValidateDefault SessionID="s" MethodID="9" Info="" DoCommit="true" ObjectID="13,42" ClassID="c" DebugLevel="0" IsCalledFromAnotherMethod="false" ReadOnly="false" GetDebugText="false" OptimizedGridUpdates="false"/>"#;
  let request: owned::MethodValidateDefault = de::from_str(xml).unwrap();
  let borrowed = request.as_borrowed();
  assert_eq!(borrowed.object_id, &[13, 42]);
  assert_eq!(borrowed.object_id.as_ptr(), request.object_id.as_ptr());
  xml::assert_xml_eq(&se::to_string(&borrowed).unwrap(), xml);
}

#[test]
fn reads_missing_method_collections_as_empty() {
  let xml = r#"<MethodValidate SessionID="s" MethodID="9" Type="VALIDATE" Info="" DoCommit="true" GetDebugText="false" OptimizedGridUpdates="false"/>"#;
  let request: owned::MethodValidate = de::from_str(xml).unwrap();
  assert_eq!(request.controls_states, []);
  assert_eq!(request.plpcall_parameters, []);
  assert_eq!(request.r#type.as_borrowed(), requests::ValidateType::Validate);
}

#[test]
fn distinguishes_empty_commands_and_rejects_unknown_commands() {
  let xml = "<Request><AuthenticationURLGet/></Request>";
  let request: owned::Request = de::from_str(xml).unwrap();
  let owned::RequestBody::AuthenticationURLGet(command) = request.body else {
    panic!("expected AuthenticationURLGet");
  };
  assert_eq!(command.as_borrowed(), requests::AuthenticationURLGet {});
  assert!(de::from_str::<owned::Request>("<Request><Unknown/></Request>").is_err());
}

#[test]
fn reads_only_the_first_command_inside_request() {
  let xml = "<Request><ProtocolInfoGet/><Unknown><Nested/></Unknown><AuthenticationURLGet/></Request>";
  let request: owned::Request = de::from_str(xml).unwrap();
  assert!(matches!(request.body, owned::RequestBody::ProtocolInfoGet(_)));
  assert!(de::from_str::<owned::Request>("<Request><Unknown/><ProtocolInfoGet/></Request>").is_err());
  assert!(de::from_str::<owned::Request>("<Request/>").is_err());
}

#[test]
fn requires_request_root() {
  assert!(de::from_str::<owned::Request>("<NotRequest><ProtocolInfoGet/></NotRequest>").is_err());
}

#[test]
fn client_envelope_can_own_borrowed_data_after_source_is_dropped() {
  let request: owned::Request = {
    let session_id = String::from("A & B");
    let name = String::from("refresh");
    requests::Request {
      body: requests::RequestBody::EmbeddedInteractionPost(requests::EmbeddedInteractionPost {
        session_id: &session_id,
        request: Some(&name),
      }),
    }
    .into_owned()
  };

  xml::assert_xml_eq(
    &se::to_string(&request).unwrap(),
    r#"<Request><EmbeddedInteractionPost SessionID="A &amp; B" Request="refresh"/></Request>"#,
  );
}

#[test]
fn converts_typed_envelope_and_vec_fields_into_owned_data() {
  let request: requests::Request<owned::ObjectsLock> = {
    let class_id = String::from("documents");
    let req = requests::ObjectsLock {
      session_id: "session",
      objects: vec![requests::Object {
        id: 42,
        class_id: &class_id,
      }],
    };
    requests::Request { body: req }.into_owned()
  };

  assert_eq!(
    request.body.objects,
    [owned::Object {
      id: 42,
      class_id: String::from("documents"),
    }],
  );
  assert_eq!(
    requests::ValidateType::Validate.into_owned(),
    owned::ValidateType::Validate
  );
}

#[test]
fn into_owned_preserves_nested_filters_plp_variants_and_id_slices() {
  let view_xml = concat!(
    r#"<ViewDataCountGetCancelable SessionID="s" ViewShortName="v" ClassID="c">"#,
    r#"<ClassFilter><ClassInfo ClassID="a"/><ClassInfo ClassID="b"/></ClassFilter>"#,
    r#"<UserFilter><OR><SimpleFilter ColumnName="C" Operator="=" Value="value"/></OR></UserFilter>"#,
    r#"</ViewDataCountGetCancelable>"#,
  );
  let view: owned::ViewDataCountGetCancelable = de::from_str(view_xml).unwrap();
  assert_eq!(view.as_borrowed().into_owned(), view);

  let plp_xml = r#"<PLPCallParameter><TargetPLPCallItem><PLPVariable MethodID="4" Name="n"/></TargetPLPCallItem><SourcePLPCallItem><PLPParameter MethodID="4" Name="n"/></SourcePLPCallItem></PLPCallParameter>"#;
  let plp: owned::PLPCallParameter = de::from_str(plp_xml).unwrap();
  assert_eq!(plp.as_borrowed().into_owned(), plp);

  let ids = [13, 42];
  let request = requests::MethodValidateDefault {
    object_id: &ids,
    ..Default::default()
  };
  assert_eq!(request.into_owned().object_id, ids);
}
