// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class NewStep extends Thing {
    public Spot at() {
        return read("at", Spot.class);
    }

    public NewStep at(Spot value) {
        put("at", value);
        return this;
    }

    public StepFields step() {
        return read("step", StepFields.class);
    }

    public NewStep step(StepFields value) {
        put("step", value);
        return this;
    }
}
