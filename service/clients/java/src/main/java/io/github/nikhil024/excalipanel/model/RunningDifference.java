// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class RunningDifference extends Thing {
    public String what() {
        return read("what", String.class);
    }

    public RunningDifference what(String value) {
        put("what", value);
        return this;
    }

    public Long model() {
        return read("model", Long.class);
    }

    public RunningDifference model(Long value) {
        put("model", value);
        return this;
    }

    public String runs() {
        return read("runs", String.class);
    }

    public RunningDifference runs(String value) {
        put("runs", value);
        return this;
    }

    public String released() {
        return read("released", String.class);
    }

    public RunningDifference released(String value) {
        put("released", value);
        return this;
    }
}
