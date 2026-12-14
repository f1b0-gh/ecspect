let ecspect_shared_0 = {"http-request-header-name"="event.ecspect.http_request_headers.name","http-request-header-value"="event.ecspect.http_request_headers.value"} in
let ecspect_shared_1 = {"email-mailbox-address"="ecspect.target.email_source.reply_to_mailboxes","email-mailbox-display"="ecspect.target.email_source.reply_to_mailboxes"} in
let ecspect_shared_2 = {"email-mailbox-address"="ecspect.target.email_source.sender_mailbox","email-mailbox-display"="ecspect.target.email_source.sender_mailbox"} in
let ecspect_shared_3 = {"email-mailbox-address"="ecspect.target.email_source.bcc_mailboxes","email-mailbox-display"="ecspect.target.email_source.bcc_mailboxes"} in
let ecspect_shared_4 = {"email-mailbox-address"="ecspect.target.email_source.cc_mailboxes","email-mailbox-display"="ecspect.target.email_source.cc_mailboxes"} in
let ecspect_shared_5 = {"email-mailbox-address"="ecspect.target.email_source.from_mailbox","email-mailbox-display"="ecspect.target.email_source.from_mailbox"} in
let ecspect_shared_6 = {"email-mailbox-address"="ecspect.target.email_source.to_mailboxes","email-mailbox-display"="ecspect.target.email_source.to_mailboxes"} in
let ecspect_shared_7 = {"email-mailbox-address"="email.ecspect.source.reply_to_mailboxes","email-mailbox-display"="email.ecspect.source.reply_to_mailboxes"} in
let ecspect_shared_8 = {"email-mailbox-address"="email.ecspect.source.sender_mailbox","email-mailbox-display"="email.ecspect.source.sender_mailbox"} in
let ecspect_shared_9 = {"email-mailbox-address"="email.ecspect.source.bcc_mailboxes","email-mailbox-display"="email.ecspect.source.bcc_mailboxes"} in
let ecspect_shared_10 = {"email-mailbox-address"="email.ecspect.source.cc_mailboxes","email-mailbox-display"="email.ecspect.source.cc_mailboxes"} in
let ecspect_shared_11 = {"email-mailbox-address"="email.ecspect.source.from_mailbox","email-mailbox-display"="email.ecspect.source.from_mailbox"} in
let ecspect_shared_12 = {"email-mailbox-address"="email.ecspect.source.to_mailboxes","email-mailbox-display"="email.ecspect.source.to_mailboxes"} in
let ecspect_shared_13 = {"dns-answer-name"="dns.answers.name","dns-answer-type"="dns.answers.type","dns-answer-data"="dns.answers.data"} in
let ecspect_shared_14 = ["user","user.target","user.effective","source.user","destination.user","client.user","server.user"] in
let ecspect_shared_15 = {"kind"="header_parameter","name"="DKIM-Signature","parameter"="d"} in
let ecspect_shared_16 = {"kind"="header_parameter","name"="DKIM-Signature","parameter"="s"} in
let ecspect_shared_17 = {"kind"="header","name"="X-Originating-IP","part"="ip_literal"} in
let ecspect_shared_18 = {"kind"="header","name"="In-Reply-To","part"="message_ids"} in
let ecspect_shared_19 = {"kind"="header","name"="References","part"="message_ids"} in
# Declarative candidates, not extracted event values or source guarantees.
let field = fun scope leaf => { path = "%{scope}.%{leaf}", owner = scope } in
let simple = fun kind bindings => { value_type = kind, fields = bindings } in
let endpoint_scopes = ["source", "source.nat", "destination", "destination.nat",
                       "client", "client.nat", "server", "server.nat"] in
let endpoint_fields = fun leaf => std.array.map (fun scope => field scope leaf) endpoint_scopes in
let url_scopes = ["url", "threat.indicator.url", "threat.enrichments.indicator.url"] in
let url_fields = fun leaf => std.array.map (fun scope => field scope leaf) url_scopes in
let tls_hashes = fun scope => [field scope "hash.md5", field scope "hash.sha1", field scope "hash.sha256"] in
let hashes = fun scope => tls_hashes scope @ [field scope "hash.sha384", field scope "hash.sha512"] in
let role = fun name value => value & { role = name } in
{
  format_version = 1,
  observables = (import "ocsf-complements.ncl") & {
    domain = (simple "string" [
      field "source" "domain", field "destination" "domain",
      field "client" "domain", field "server" "domain",
      field "dns.question" "name", field "dns.answers" "name",
    ]) & { description = "Domain or DNS name in its declared owner. URL hosts, which may be IP literals, are exposed separately as uri-host." },
    ip = simple "ip" (endpoint_fields "ip" @ [field "host" "ip", field "host.target" "ip", field "dns" "resolved_ip", field "related" "ip"]),
    port = simple "port" (endpoint_fields "port" @ url_fields "port"),
    hash = (simple "string" (hashes "file" @ hashes "dll" @ hashes "process"
      @ hashes "process.parent" @ hashes "email.attachments.file"
      @ hashes "threat.indicator.file" @ hashes "threat.enrichments.indicator.file"
      @ [field "related" "hash", field "event" "hash"]))
      & { description = "Content hashes. Generic event/related hashes have no inferred algorithm; certificate hashes stay separate." },
    uri = (simple "string" [
      field "url" "original", field "url" "full",
      field "threat.indicator.url" "original", field "threat.indicator.url" "full",
      field "threat.enrichments.indicator.url" "original", field "threat.enrichments.indicator.url" "full",
    ]) & { description = "Observed URL/URI or request target according to native field meaning; never invent a full URL." },
    "uri-scheme" = simple "string" (url_fields "scheme"),
    "uri-host" = (simple "string" (url_fields "domain"))
      & { description = "Native URL host, which may be a domain name or an IP literal; not necessarily a DNS domain." },
    "uri-tld" = (simple "string" (url_fields "top_level_domain"))
      & { description = "Native effective TLD/public suffix, e.g. co.uk, not simply the last label. May be absent." },
    "uri-path" = simple "string" (url_fields "path"),
    "uri-query" = (simple "string" (url_fields "query"))
      & { description = "Native query without the leading question mark; absent and empty remain distinct. No parameter parsing." },
    "uri-fragment" = simple "string" (url_fields "fragment"),
    "user-agent" = simple "string" [field "user_agent" "original"],
    "email-src" = (simple "string" [field "email" "from.address", field "email" "sender.address"])
      & { description = "From and sender remain distinct source roles, identified by their field paths." },
    "email-dest" = (simple "string" [field "email" "to.address", field "email" "cc.address", field "email" "bcc.address"])
      & { description = "To, CC and BCC remain distinct; address arrays are never implicitly paired." },
    "email-subject" = simple "string" [field "email" "subject"],
    "email-x-mailer" = simple "string" [field "email" "x_mailer"],
    "email-message-id" = simple "string" [field "email" "message_id"],
    filename = simple "string" [
      field "file" "name", field "dll" "name", field "email.attachments.file" "name",
      field "threat.indicator.file" "name", field "threat.enrichments.indicator.file" "name",
    ],
    host = (simple "string" [field "host" "name", field "host" "hostname", field "host" "id",
      field "host.target" "name", field "host.target" "hostname", field "host.target" "id",
      field "related" "hosts"])
      & { description = "Host names or identifiers; native roles and generic seen identifiers remain distinguishable by path." },
    user = simple "string" [field "user" "name", field "user" "id",
      field "user.target" "name", field "user.target" "id",
      field "user.effective" "name", field "user.effective" "id",
      field "source.user" "name", field "source.user" "id",
      field "destination.user" "name", field "destination.user" "id",
      field "client.user" "name", field "client.user" "id",
      field "server.user" "name", field "server.user" "id", field "related" "user"],
    cookie = {
      required_observables = ["cookie-name", "cookie-value"],
      optional_observables = ["cookie-domain", "cookie-path"],
      associations = [{
        fields = { "cookie-name" = "event.ecspect.http_cookies.name", "cookie-value" = "event.ecspect.http_cookies.value" },
        optional_fields = { "cookie-domain" = "event.ecspect.http_cookies.domain", "cookie-path" = "event.ecspect.http_cookies.path" },
        context_fields = [field "event.ecspect.http_cookies" "secure", field "event.ecspect.http_cookies" "http_only", field "event.ecspect.http_cookies" "samesite"],
      }],
    },
    "x509-fingerprint" = (simple "string" (tls_hashes "tls.client" @ tls_hashes "tls.server"))
      & { description = "Native TLS certificate fingerprints; never inferred from arbitrary file-content hashes or certificate serial numbers." },
    regkey = (simple "string" [field "registry" "key", field "registry" "path"])
      & { description = "Native key and full registry path have distinct meanings; preserve field identity and hive/value context." },
    md5 = { required_observables = ["hash"], algorithm = "md5" },
    sha1 = { required_observables = ["hash"], algorithm = "sha1" },
    sha256 = { required_observables = ["hash"], algorithm = "sha256" },
    "ip-port" = {
      required_observables = ["ip", "port"],
      linked_fields = std.array.map (fun scope => {
        ip = "%{scope}.ip", port = "%{scope}.port",
      }) endpoint_scopes,
    },
    "filename-md5" = {
      required_observables = ["filename", "md5"],
      linked_fields = std.array.map (fun scope => {
        filename = "%{scope}.name", hash = "%{scope}.hash.md5",
      }) ["file", "dll", "email.attachments.file", "threat.indicator.file", "threat.enrichments.indicator.file"],
    },

    # Role selections and qualified associations for the agreed baseline.
    "ip-src" = role "source" (simple "ip" [field "source" "ip"]),
    "port-src" = role "source" (simple "port" [field "source" "port"]),
    "ip-src-nat" = role "source-nat" (simple "ip" [field "source.nat" "ip"]),
    "port-src-nat" = role "source-nat" (simple "port" [field "source.nat" "port"]),
    "domain-src" = role "source" (simple "string" [field "source" "domain"]),
    "ip-dst" = role "destination" (simple "ip" [field "destination" "ip"]),
    "port-dst" = role "destination" (simple "port" [field "destination" "port"]),
    "ip-dst-nat" = role "destination-nat" (simple "ip" [field "destination.nat" "ip"]),
    "port-dst-nat" = role "destination-nat" (simple "port" [field "destination.nat" "port"]),
    "domain-dst" = role "destination" (simple "string" [field "destination" "domain"]),
    "ip-client" = role "client" (simple "ip" [field "client" "ip"]),
    "port-client" = role "client" (simple "port" [field "client" "port"]),
    "ip-client-nat" = role "client-nat" (simple "ip" [field "client.nat" "ip"]),
    "port-client-nat" = role "client-nat" (simple "port" [field "client.nat" "port"]),
    "domain-client" = role "client" (simple "string" [field "client" "domain"]),
    "ip-server" = role "server" (simple "ip" [field "server" "ip"]),
    "port-server" = role "server" (simple "port" [field "server" "port"]),
    "ip-server-nat" = role "server-nat" (simple "ip" [field "server.nat" "ip"]),
    "port-server-nat" = role "server-nat" (simple "port" [field "server.nat" "port"]),
    "domain-server" = role "server" (simple "string" [field "server" "domain"]),
    "ip-host" = role "host" (simple "ip" [field "host" "ip", field "host.target" "ip"]),
    "ip-dns-resolved" = role "dns-resolved" (simple "ip" [field "dns" "resolved_ip"]),
    "network-transport" = simple "string" [field "network" "transport"],
    "network-flow" = {
      required_observables = ["ip-src", "ip-dst", "network-transport"],
      optional_observables = ["port-src", "port-dst"],
      associations = [{
        relation = "network_flow",
        fields = { "ip-src" = "source.ip", "ip-dst" = "destination.ip", "network-transport" = "network.transport" },
        optional_fields = { "port-src" = "source.port", "port-dst" = "destination.port" },
        context_fields = [field "network" "protocol"],
      }],
    },
    "network-flow-nat" = {
      required_observables = ["ip-src-nat", "ip-dst-nat", "network-transport"],
      optional_observables = ["port-src-nat", "port-dst-nat"],
      associations = [{
        relation = "network_flow",
        fields = { "ip-src-nat" = "source.nat.ip", "ip-dst-nat" = "destination.nat.ip", "network-transport" = "network.transport" },
        optional_fields = { "port-src-nat" = "source.nat.port", "port-dst-nat" = "destination.nat.port" },
        context_fields = [field "network" "protocol"],
      }],
    },
    "dns-question-name" = role "question" (simple "string" [field "dns.question" "name"]),
    "dns-question-type" = role "question" (simple "string" [field "dns.question" "type"]),
    "dns-answer-name" = role "answer" (simple "string" [field "dns.answers" "name"]),
    "dns-answer-type" = role "answer" (simple "string" [field "dns.answers" "type"]),
    "dns-answer-data" = role "answer" (simple "string" [field "dns.answers" "data"]),
    "dns-record" = {
      required_observables = ["dns-answer-name", "dns-answer-type", "dns-answer-data"],
      associations = [{ fields = ecspect_shared_13, context_fields = [field "dns.answers" "class", field "dns.answers" "ttl"] }],
    },
    "domain-ip" = {
      description = "DNS A/AAAA record association, preserving the answer occurrence and type predicate. Address data remains native text; no IP value parser or source guarantee is provided.",
      required_observables = ["dns-record"],
      associations = std.array.map (fun kind => { fields = ecspect_shared_13, conditions = [{ field = "dns.answers.type", equals = kind }] }) ["A", "AAAA"],
    },
    "uri-registered-domain" = simple "string" (url_fields "registered_domain"),
    "uri-subdomain" = simple "string" (url_fields "subdomain"),
    "domain-registered" = simple "string" (url_fields "registered_domain" @ [field "dns.question" "registered_domain"]),
    "domain-subdomain" = simple "string" (url_fields "subdomain" @ [field "dns.question" "subdomain"]),
    "domain-public-suffix" = simple "string" (url_fields "top_level_domain" @ [field "dns.question" "top_level_domain"]),
    "tls-sni" = role "requested-server" (simple "string" [field "tls.client" "server_name"]),
    "http-method" = role "request" (simple "string" [field "http.request" "method"]),
    "http-referer" = role "request" (simple "string" [field "http.request" "referrer"]),
    "http-request-header-name" = role "request" (simple "string" [field "event.ecspect.http_request_headers" "name"]),
    "http-request-header-value" = role "request" (simple "string" [field "event.ecspect.http_request_headers" "value"]),
    "http-request-header" = {
      required_observables = ["http-request-header-name", "http-request-header-value"],
      linked_fields = [ecspect_shared_0],
    },
    "http-response-header-name" = role "response" (simple "string" [field "event.ecspect.http_response_headers" "name"]),
    "http-response-header-value" = role "response" (simple "string" [field "event.ecspect.http_response_headers" "value"]),
    "http-response-header" = {
      required_observables = ["http-response-header-name", "http-response-header-value"],
      linked_fields = [{ "http-response-header-name" = "event.ecspect.http_response_headers.name", "http-response-header-value" = "event.ecspect.http_response_headers.value" }],
    },
    "cookie-name" = simple "string" [field "event.ecspect.http_cookies" "name"],
    "cookie-value" = simple "string" [field "event.ecspect.http_cookies" "value"],
    "cookie-domain" = simple "string" [field "event.ecspect.http_cookies" "domain"],
    "cookie-path" = simple "string" [field "event.ecspect.http_cookies" "path"],
    "email-from" = role "from" (simple "string" [field "email" "from.address"]),
    "email-sender" = role "sender" (simple "string" [field "email" "sender.address"]),
    "email-reply-to" = role "reply-to" (simple "string" [field "email" "reply_to.address"]),
    "email-to" = role "to" (simple "string" [field "email" "to.address"]),
    "email-cc" = role "cc" (simple "string" [field "email" "cc.address"]),
    "email-bcc" = role "bcc" (simple "string" [field "email" "bcc.address"]),
    "email-address" = simple "string" [field "email" "from.address", field "email" "sender.address", field "email" "reply_to.address", field "email" "to.address", field "email" "cc.address", field "email" "bcc.address"],
    "email-local-id" = simple "string" [field "email" "local_id"],
    "email-content-type" = simple "string" [field "email" "content_type"],
    "email-mail-from" = role "mail-from" (simple "string" [field "email.ecspect.source" "smtp_from", field "ecspect.target.email_source" "smtp_from"]),
    "email-return-path" = role "return-path" (simple "string" [field "email.ecspect.source" "return_path", field "ecspect.target.email_source" "return_path"]),
    "email-helo" = role "helo" (simple "string" [field "ecspect.target.email_source" "smtp_hello"]),
    "email-thread-id" = role "thread-id" (simple "string" [field "email.ecspect.source" "thread_id", field "ecspect.target.email" "thread_id"]),
    "email-raw-header" = role "raw-header" (simple "string" [field "email.ecspect.source" "raw_header", field "ecspect.target.email_source" "raw_header"]),
    "email-dkim-domain" = role "dkim-domain" (simple "string" [field "email.ecspect.authentication" "dkim_domain"]),
    "filepath" = simple "string" [field "file" "path", field "dll" "path", field "threat.indicator.file" "path", field "threat.enrichments.indicator.file" "path"],
    "file-directory" = simple "string" [field "file" "directory", field "threat.indicator.file" "directory", field "threat.enrichments.indicator.file" "directory"],
    "file-extension" = simple "string" [field "file" "extension", field "threat.indicator.file" "extension", field "threat.enrichments.indicator.file" "extension"],
    "sha512" = { required_observables = ["hash"], algorithm = "sha512" },
    "filename-hash" = {
      required_observables = ["filename", "hash"],
      linked_fields = std.array.flatten (std.array.map (fun scope => std.array.map (fun algorithm => {
        "filename" = "%{scope}.name", hash = "%{scope}.hash.%{algorithm}",
      }) ["md5", "sha1", "sha256", "sha384", "sha512"]) ["file", "dll", "threat.indicator.file", "threat.enrichments.indicator.file", "email.attachments.file"]),
    },
    "filepath-hash" = {
      required_observables = ["filepath", "hash"],
      linked_fields = std.array.flatten (std.array.map (fun scope => std.array.map (fun algorithm => {
        "filepath" = "%{scope}.path", hash = "%{scope}.hash.%{algorithm}",
      }) ["md5", "sha1", "sha256", "sha384", "sha512"]) ["file", "dll", "threat.indicator.file", "threat.enrichments.indicator.file"]),
    },
    "host-name" = simple "string" [field "host" "name", field "host.target" "name"],
    "host-hostname" = simple "string" [field "host" "hostname", field "host.target" "hostname"],
    "host-id" = simple "string" [field "host" "id", field "host.target" "id"],
    "mac" = simple "string" [field "host" "mac", field "host.target" "mac"],
    "user-name" = simple "string" [field "user" "name", field "user.target" "name", field "user.effective" "name", field "source.user" "name", field "destination.user" "name", field "client.user" "name", field "server.user" "name", field "process.user" "name", field "process.parent.user" "name"],
    "user-id" = simple "string" [field "user" "id", field "user.target" "id", field "user.effective" "id", field "source.user" "id", field "destination.user" "id", field "client.user" "id", field "server.user" "id", field "process.user" "id", field "process.parent.user" "id"],
    "user-domain" = simple "string" [field "user" "domain", field "user.target" "domain", field "user.effective" "domain", field "source.user" "domain", field "destination.user" "domain", field "client.user" "domain", field "server.user" "domain"],
    "user-actor-name" = role "actor" (simple "string" [field "user" "name"]),
    "user-actor-id" = role "actor" (simple "string" [field "user" "id"]),
    "user-target-name" = role "target" (simple "string" [field "user.target" "name"]),
    "user-target-id" = role "target" (simple "string" [field "user.target" "id"]),
    "user-effective-name" = role "effective" (simple "string" [field "user.effective" "name"]),
    "user-effective-id" = role "effective" (simple "string" [field "user.effective" "id"]),
    "account-name" = {
      required_observables = ["user-name", "user-domain"],
      linked_fields = std.array.map (fun scope => { "user-name" = "%{scope}.name", "user-domain" = "%{scope}.domain" }) ecspect_shared_14,
    },
    "account-id" = {
      required_observables = ["user-id", "user-domain"],
      linked_fields = std.array.map (fun scope => { "user-id" = "%{scope}.id", "user-domain" = "%{scope}.domain" }) ecspect_shared_14,
    },
    "process-id" = simple "string" [field "process" "entity_id", field "process.parent" "entity_id"],
    "process-name" = simple "string" [field "process" "name", field "process.parent" "name"],
    "process-executable" = simple "string" [field "process" "executable", field "process.parent" "executable"],
    "process-command-line" = simple "string" [field "process" "command_line", field "process.parent" "command_line"],
    "process" = {
      required_observables = ["process-id"],
      associations = std.array.map (fun scope => { fields = { "process-id" = "%{scope}.entity_id" }, context_fields = [field scope "pid", field scope "start"] }) ["process", "process.parent"],
    },
    "x509-serial" = simple "string" [field "tls.client.x509" "serial_number", field "tls.server.x509" "serial_number"],
    "x509-issuer" = simple "string" [field "tls.client.x509" "issuer.distinguished_name", field "tls.server.x509" "issuer.distinguished_name"],
    "x509-subject" = simple "string" [field "tls.client.x509" "subject.distinguished_name", field "tls.server.x509" "subject.distinguished_name"],
    "x509-san" = simple "string" [field "tls.client.x509" "alternative_names", field "tls.server.x509" "alternative_names"],
    "x509-identity" = {
      required_observables = ["x509-serial", "x509-issuer"],
      optional_observables = ["x509-subject"],
      associations = std.array.map (fun scope => {
        fields = { "x509-serial" = "%{scope}.serial_number", "x509-issuer" = "%{scope}.issuer.distinguished_name" },
        optional_fields = { "x509-subject" = "%{scope}.subject.distinguished_name" },
        context_fields = [field scope "not_before", field scope "not_after"],
      }) ["tls.client.x509", "tls.server.x509"],
    },
    "x509-fingerprint-md5" = { required_observables = ["x509-fingerprint"], algorithm = "md5" },
    "x509-fingerprint-sha1" = { required_observables = ["x509-fingerprint"], algorithm = "sha1" },
    "x509-fingerprint-sha256" = { required_observables = ["x509-fingerprint"], algorithm = "sha256" },
    "registry-hive" = simple "string" [field "registry" "hive"],
    "registry-key" = simple "string" [field "registry" "key"],
    "registry-value-name" = simple "string" [field "registry" "value"],
    "registry-value-type" = simple "string" [field "registry" "data.type"],
    "registry-data-string" = simple "string" [field "registry" "data.strings"],
    "registry-data-bytes" = simple "string" [field "registry" "data.bytes"],
    "registry-value" = {
      required_observables = ["registry-hive", "registry-key", "registry-value-name"],
      optional_observables = ["registry-value-type", "registry-data-string", "registry-data-bytes"],
      associations = [{
        fields = { "registry-hive" = "registry.hive", "registry-key" = "registry.key", "registry-value-name" = "registry.value" },
        optional_fields = { "registry-value-type" = "registry.data.type", "registry-data-string" = "registry.data.strings", "registry-data-bytes" = "registry.data.bytes" },
      }],
    },
    "email-received" = { "value_type" = "string", "fields" = [{ "path" = "email.ecspect.source.raw_header", "owner" = "email.ecspect.source", "selector" = { "kind" = "header", "name" = "Received", "part" = "text" } }, { "path" = "ecspect.target.email_source.raw_header", "owner" = "ecspect.target.email_source", "selector" = { "kind" = "header", "name" = "Received", "part" = "text" } }] },
    "email-in-reply-to" = { "value_type" = "string", "fields" = [{ "path" = "email.ecspect.source.raw_header", "owner" = "email.ecspect.source", "selector" = ecspect_shared_18 }, { "path" = "ecspect.target.email_source.raw_header", "owner" = "ecspect.target.email_source", "selector" = ecspect_shared_18 }] },
    "email-references" = { "value_type" = "string", "fields" = [{ "path" = "email.ecspect.source.raw_header", "owner" = "email.ecspect.source", "selector" = ecspect_shared_19 }, { "path" = "ecspect.target.email_source.raw_header", "owner" = "ecspect.target.email_source", "selector" = ecspect_shared_19 }] },
    "email-dkim-selector" = { "value_type" = "string", "fields" = [{ "path" = "email.ecspect.source.raw_header", "owner" = "email.ecspect.source", "selector" = ecspect_shared_16 }, { "path" = "ecspect.target.email_source.raw_header", "owner" = "ecspect.target.email_source", "selector" = ecspect_shared_16 }] },
    "email-dkim-signing-domain" = { "value_type" = "string", "fields" = [{ "path" = "email.ecspect.source.raw_header", "owner" = "email.ecspect.source", "selector" = ecspect_shared_15 }, { "path" = "ecspect.target.email_source.raw_header", "owner" = "ecspect.target.email_source", "selector" = ecspect_shared_15 }] },
    "email-spf-mail-from" = { "value_type" = "string", "fields" = [{ "path" = "email.ecspect.source.raw_header", "owner" = "email.ecspect.source", "selector" = { "kind" = "spf_identity", "identity" = "mail_from" } }, { "path" = "ecspect.target.email_source.raw_header", "owner" = "ecspect.target.email_source", "selector" = { "kind" = "spf_identity", "identity" = "mail_from" } }] },
    "email-spf-helo" = { "value_type" = "string", "fields" = [{ "path" = "email.ecspect.source.raw_header", "owner" = "email.ecspect.source", "selector" = { "kind" = "spf_identity", "identity" = "helo" } }, { "path" = "ecspect.target.email_source.raw_header", "owner" = "ecspect.target.email_source", "selector" = { "kind" = "spf_identity", "identity" = "helo" } }] },
    "email-originating-ip" = { "value_type" = "ip", "fields" = [{ "path" = "email.ecspect.source.raw_header", "owner" = "email.ecspect.source", "selector" = ecspect_shared_17 }, { "path" = "ecspect.target.email_source.raw_header", "owner" = "ecspect.target.email_source", "selector" = ecspect_shared_17 }, { "path" = "ecspect.target.email_source.x_originating_ip_refs", "owner" = "ecspect.target.email_source", "selector" = { "kind" = "reference", "schema" = "events/messaging/email", "binding" = "email_source_originating_ips", "target" = "related.ip" } }, { "path" = "email.ecspect.source.x_originating_ip_refs", "owner" = "email.ecspect.source", "selector" = { "kind" = "reference", "schema" = "events/messaging/email", "binding" = "embedded_email_source_originating_ips", "target" = "related.ip" } }], "role" = "originating" },
    "email-rcpt-to" = { "value_type" = "string", "role" = "rcpt-to", "fields" = [{ "path" = "ecspect.target.email_source.smtp_to_refs", "owner" = "ecspect.target.email_source", "selector" = { "kind" = "reference", "schema" = "events/messaging/email", "binding" = "email_source_smtp_to_refs", "target" = "email.to.address" } }, { "path" = "email.ecspect.source.smtp_to_refs", "owner" = "email.ecspect.source", "selector" = { "kind" = "reference", "schema" = "events/messaging/email", "binding" = "embedded_email_source_smtp_to_refs", "target" = "email.to.address" } }] },
    "email-link" = { "value_type" = "string", "role" = "associated-link", "fields" = [{ "path" = "email.ecspect.urls.refs", "owner" = "email.ecspect.urls", "selector" = { "kind" = "reference", "schema" = "events/messaging/email", "binding" = "embedded_email_source_urls", "target" = "url.original" } }], "description" = "URI selected within the exactly referenced URL occurrence. Does not infer body/attachment position or a reconstructed URI." },
    "email-link-full" = { "value_type" = "string", "role" = "associated-link", "fields" = [{ "path" = "email.ecspect.urls.refs", "owner" = "email.ecspect.urls", "selector" = { "kind" = "reference", "schema" = "events/messaging/email", "binding" = "embedded_email_source_urls", "target" = "url.full" } }], "description" = "URI selected within the exactly referenced URL occurrence. Does not infer body/attachment position or a reconstructed URI." },
    "email-mailbox-address" = { "value_type" = "string", "fields" = [{ "path" = "email.ecspect.source.from_mailbox", "owner" = "email.ecspect.source", "selector" = { "kind" = "mailbox", "part" = "address" } }, { "path" = "email.ecspect.source.sender_mailbox", "owner" = "email.ecspect.source", "selector" = { "kind" = "mailbox", "part" = "address" } }, { "path" = "email.ecspect.source.reply_to_mailboxes", "owner" = "email.ecspect.source", "selector" = { "kind" = "mailbox", "part" = "address" } }, { "path" = "email.ecspect.source.to_mailboxes", "owner" = "email.ecspect.source", "selector" = { "kind" = "mailbox", "part" = "address" } }, { "path" = "email.ecspect.source.cc_mailboxes", "owner" = "email.ecspect.source", "selector" = { "kind" = "mailbox", "part" = "address" } }, { "path" = "email.ecspect.source.bcc_mailboxes", "owner" = "email.ecspect.source", "selector" = { "kind" = "mailbox", "part" = "address" } }, { "path" = "ecspect.target.email_source.from_mailbox", "owner" = "ecspect.target.email_source", "selector" = { "kind" = "mailbox", "part" = "address" } }, { "path" = "ecspect.target.email_source.sender_mailbox", "owner" = "ecspect.target.email_source", "selector" = { "kind" = "mailbox", "part" = "address" } }, { "path" = "ecspect.target.email_source.reply_to_mailboxes", "owner" = "ecspect.target.email_source", "selector" = { "kind" = "mailbox", "part" = "address" } }, { "path" = "ecspect.target.email_source.to_mailboxes", "owner" = "ecspect.target.email_source", "selector" = { "kind" = "mailbox", "part" = "address" } }, { "path" = "ecspect.target.email_source.cc_mailboxes", "owner" = "ecspect.target.email_source", "selector" = { "kind" = "mailbox", "part" = "address" } }, { "path" = "ecspect.target.email_source.bcc_mailboxes", "owner" = "ecspect.target.email_source", "selector" = { "kind" = "mailbox", "part" = "address" } }] },
    "email-mailbox-display" = { "value_type" = "string", "fields" = [{ "path" = "email.ecspect.source.from_mailbox", "owner" = "email.ecspect.source", "selector" = { "kind" = "mailbox", "part" = "display_name" } }, { "path" = "email.ecspect.source.sender_mailbox", "owner" = "email.ecspect.source", "selector" = { "kind" = "mailbox", "part" = "display_name" } }, { "path" = "email.ecspect.source.reply_to_mailboxes", "owner" = "email.ecspect.source", "selector" = { "kind" = "mailbox", "part" = "display_name" } }, { "path" = "email.ecspect.source.to_mailboxes", "owner" = "email.ecspect.source", "selector" = { "kind" = "mailbox", "part" = "display_name" } }, { "path" = "email.ecspect.source.cc_mailboxes", "owner" = "email.ecspect.source", "selector" = { "kind" = "mailbox", "part" = "display_name" } }, { "path" = "email.ecspect.source.bcc_mailboxes", "owner" = "email.ecspect.source", "selector" = { "kind" = "mailbox", "part" = "display_name" } }, { "path" = "ecspect.target.email_source.from_mailbox", "owner" = "ecspect.target.email_source", "selector" = { "kind" = "mailbox", "part" = "display_name" } }, { "path" = "ecspect.target.email_source.sender_mailbox", "owner" = "ecspect.target.email_source", "selector" = { "kind" = "mailbox", "part" = "display_name" } }, { "path" = "ecspect.target.email_source.reply_to_mailboxes", "owner" = "ecspect.target.email_source", "selector" = { "kind" = "mailbox", "part" = "display_name" } }, { "path" = "ecspect.target.email_source.to_mailboxes", "owner" = "ecspect.target.email_source", "selector" = { "kind" = "mailbox", "part" = "display_name" } }, { "path" = "ecspect.target.email_source.cc_mailboxes", "owner" = "ecspect.target.email_source", "selector" = { "kind" = "mailbox", "part" = "display_name" } }, { "path" = "ecspect.target.email_source.bcc_mailboxes", "owner" = "ecspect.target.email_source", "selector" = { "kind" = "mailbox", "part" = "display_name" } }] },
    "email-mailbox" = { "required_observables" = ["email-mailbox-address", "email-mailbox-display"], "linked_fields" = [ecspect_shared_11, ecspect_shared_8, ecspect_shared_7, ecspect_shared_12, ecspect_shared_10, ecspect_shared_9, ecspect_shared_5, ecspect_shared_2, ecspect_shared_1, ecspect_shared_6, ecspect_shared_4, ecspect_shared_3], "description" = "Address and display name from the same raw mailbox string and its exact occurrence, never from independent arrays. A mailbox without a display name still supports the address primitive." },
    "email-mailbox-from" = { "role" = "from", "required_observables" = ["email-mailbox"], "linked_fields" = [ecspect_shared_11, ecspect_shared_5] },
    "email-mailbox-sender" = { "role" = "sender", "required_observables" = ["email-mailbox"], "linked_fields" = [ecspect_shared_8, ecspect_shared_2] },
    "email-mailbox-reply-to" = { "role" = "reply-to", "required_observables" = ["email-mailbox"], "linked_fields" = [ecspect_shared_7, ecspect_shared_1] },
    "email-mailbox-to" = { "role" = "to", "required_observables" = ["email-mailbox"], "linked_fields" = [ecspect_shared_12, ecspect_shared_6] },
    "email-mailbox-cc" = { "role" = "cc", "required_observables" = ["email-mailbox"], "linked_fields" = [ecspect_shared_10, ecspect_shared_4] },
    "email-mailbox-bcc" = { "role" = "bcc", "required_observables" = ["email-mailbox"], "linked_fields" = [ecspect_shared_9, ecspect_shared_3] },
    "http-host" = { "role" = "request", "required_observables" = ["http-request-header"], "associations" = [{ "fields" = ecspect_shared_0, "conditions" = [{ "field" = "event.ecspect.http_request_headers.name", "equals" = "host", "comparison" = "ascii_case_insensitive" }] }] },
    "http-user-agent-header" = { "role" = "request", "required_observables" = ["http-request-header"], "associations" = [{ "fields" = ecspect_shared_0, "conditions" = [{ "field" = "event.ecspect.http_request_headers.name", "equals" = "user-agent", "comparison" = "ascii_case_insensitive" }] }] },
    "http-referer-header" = { "role" = "request", "required_observables" = ["http-request-header"], "associations" = [{ "fields" = ecspect_shared_0, "conditions" = [{ "field" = "event.ecspect.http_request_headers.name", "equals" = "referer", "comparison" = "ascii_case_insensitive" }] }] },
    "account" = { "required_observables" = ["user", "user-domain"], "linked_fields" = [{ "user" = "user.name", "user-domain" = "user.domain" }, { "user" = "user.id", "user-domain" = "user.domain" }, { "user" = "user.target.name", "user-domain" = "user.target.domain" }, { "user" = "user.target.id", "user-domain" = "user.target.domain" }, { "user" = "user.effective.name", "user-domain" = "user.effective.domain" }, { "user" = "user.effective.id", "user-domain" = "user.effective.domain" }, { "user" = "source.user.name", "user-domain" = "source.user.domain" }, { "user" = "source.user.id", "user-domain" = "source.user.domain" }, { "user" = "destination.user.name", "user-domain" = "destination.user.domain" }, { "user" = "destination.user.id", "user-domain" = "destination.user.domain" }, { "user" = "client.user.name", "user-domain" = "client.user.domain" }, { "user" = "client.user.id", "user-domain" = "client.user.domain" }, { "user" = "server.user.name", "user-domain" = "server.user.domain" }, { "user" = "server.user.id", "user-domain" = "server.user.domain" }], "description" = "Domain-qualified account name or identifier in the same occurrence. Tenant identity is not inferred from unrelated cloud fields." },
    "fuzzy-hash-ssdeep" = { "value_type" = "string", "fields" = [{ "path" = "file.hash.ssdeep", "owner" = "file" }, { "path" = "dll.hash.ssdeep", "owner" = "dll" }, { "path" = "email.attachments.file.hash.ssdeep", "owner" = "email.attachments.file" }, { "path" = "threat.indicator.file.hash.ssdeep", "owner" = "threat.indicator.file" }, { "path" = "threat.enrichments.indicator.file.hash.ssdeep", "owner" = "threat.enrichments.indicator.file" }], "description" = "Similarity hash; intentionally separate from exact content-hash algorithms." },
    "fuzzy-hash-tlsh" = { "value_type" = "string", "fields" = [{ "path" = "file.hash.tlsh", "owner" = "file" }, { "path" = "dll.hash.tlsh", "owner" = "dll" }, { "path" = "email.attachments.file.hash.tlsh", "owner" = "email.attachments.file" }, { "path" = "threat.indicator.file.hash.tlsh", "owner" = "threat.indicator.file" }, { "path" = "threat.enrichments.indicator.file.hash.tlsh", "owner" = "threat.enrichments.indicator.file" }], "description" = "Similarity hash; intentionally separate from exact content-hash algorithms." },
    "email-message" = { "description" = "Message metadata when Message-ID is observed; individual fields remain usable without it. Recipient arrays retain their roles and order.", "required_observables" = ["email-message-id"], "optional_observables" = ["email-from", "email-sender", "email-reply-to", "email-to", "email-cc", "email-bcc", "email-subject", "email-x-mailer", "email-content-type", "email-local-id"], "associations" = [{ "fields" = { "email-message-id" = "email.message_id" }, "optional_fields" = { "email-from" = "email.from.address", "email-sender" = "email.sender.address", "email-reply-to" = "email.reply_to.address", "email-to" = "email.to.address", "email-cc" = "email.cc.address", "email-bcc" = "email.bcc.address", "email-subject" = "email.subject", "email-x-mailer" = "email.x_mailer", "email-content-type" = "email.content_type", "email-local-id" = "email.local_id" }, "context_fields" = [{ "path" = "email.origination_timestamp", "owner" = "email" }, { "path" = "email.delivery_timestamp", "owner" = "email" }, { "path" = "email.direction", "owner" = "email" }] }] },
  },
}
