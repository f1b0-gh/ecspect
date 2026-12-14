# Layouts already admitted by the native inventory User variant.
let text = fun path => {source = path, encoding = "text"} in
let person_uid = text "uid" in
let account_uid = text "account.uid" in
let account_numeric_uid = {source = "account.uid_numeric", encoding = "long_decimal"} in
let person_name = text "name" in
let account_name = text "account.name" in
let tuple = fun tag => fun members => {layout = tag, slots = members} in
{
  scope = ["ecspect.inventory.context", "inventory_subject"],
  subject_reference = {field = "ecspect.target.user_observation.subject_ref", binding = "inventory_user_subject"},
  uid = {
    field = "id",
    discriminator = "ecspect.identity.layout",
    scalar = person_uid,
    tuples = [
      tuple "account" [account_uid],
      tuple "account_numeric" [account_uid, account_numeric_uid],
      tuple "producer_account" [person_uid, account_uid],
      tuple "producer_account_numeric" [person_uid, account_uid, account_numeric_uid],
    ],
  },
  name = {
    field = "name",
    discriminator = "ecspect.identity.name_layout",
    scalar = person_name,
    tuples = [
      tuple "account" [account_name],
      tuple "reported_account" [person_name, account_name],
    ],
  },
  account = {
    discriminator = "ecspect.account.identity_layout",
    cases = [
      tuple "name" [account_name],
      tuple "uid" [account_uid],
      tuple "uid_name" [account_uid, account_name],
      tuple "uid_numeric" [account_uid, account_numeric_uid],
      tuple "uid_numeric_name" [account_uid, account_numeric_uid, account_name],
    ],
  },
}
