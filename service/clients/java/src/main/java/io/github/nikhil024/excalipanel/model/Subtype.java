// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.annotation.JsonEnumDefaultValue;
import com.fasterxml.jackson.annotation.JsonValue;

/** What kind of an app, a store, a piece of code or a node something is. Each kind of object has some of its own. */
public enum Subtype {
    WEB_APP("web-app"),
    MOBILE_APP("mobile-app"),
    DESKTOP_APP("desktop-app"),
    SERVICE("service"),
    API("api"),
    JOB("job"),
    COMMAND_LINE("command-line"),
    DATABASE("database"),
    CACHE("cache"),
    QUEUE("queue"),
    TOPIC("topic"),
    FILE_STORAGE("file-storage"),
    SEARCH("search"),
    CLASS("class"),
    INTERFACE("interface"),
    STRUCT("struct"),
    ENUM("enum"),
    TABLE("table"),
    TYPE("type"),
    CLOUD("cloud"),
    REGION("region"),
    CLUSTER("cluster"),
    SERVER("server"),
    CONTAINER_RUNTIME("container-runtime"),
    LOAD_BALANCER("load-balancer"),
    FIREWALL("firewall"),
    DNS("dns"),
    OTHER("other"),
    FUNCTION("function"),
    /** Something that this version of the client doesn't know yet. It can't be sent. */
    @JsonEnumDefaultValue
    UNKNOWN_TO_CLIENT("unknown-to-client");

    private final String word;

    Subtype(String word) {
        this.word = word;
    }

    /** As it's written in JSON. */
    @JsonValue
    public String word() {
        return word;
    }
}
