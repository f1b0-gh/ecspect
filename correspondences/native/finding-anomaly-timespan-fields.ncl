# Keep each reported unit and time representation in its declared slot.
let unit = fun leaf => {signed_long = leaf, exact_decimal = "%{leaf}_decimal"} in
{
  durations = {
    duration = {signed_long = "duration_millis"},
    duration_secs = unit "duration_seconds",
    duration_mins = unit "duration_minutes",
    duration_hours = unit "duration_hours",
    duration_days = unit "duration_days",
    duration_weeks = unit "duration_weeks",
    duration_months = unit "duration_months",
    duration_years = unit "duration_years",
  },
  interval = {
    start_time = "start_time_millis",
    end_time = "end_time_millis",
    start_time_dt = "start_time_dt",
    end_time_dt = "end_time_dt",
  },
  type_label = "type_label",
  type_id = {
    known = {target = "duration_type", values = {
      "1" = "milliseconds", "2" = "seconds", "3" = "minutes", "4" = "hours",
      "5" = "days", "6" = "weeks", "7" = "months", "8" = "years", "9" = "time_interval",
    }},
    unresolved = {target = "unmapped_type_code", values = [0, 99]},
  },
}
