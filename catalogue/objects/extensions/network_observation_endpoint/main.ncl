let endpoint = import "../../../library/network-observation-endpoint.ncl" in
{name = "network_observation_endpoint", instantiated_as = "endpoint",
 within = ["network_observation"], roles = ["target"], fields = endpoint.definitions}
