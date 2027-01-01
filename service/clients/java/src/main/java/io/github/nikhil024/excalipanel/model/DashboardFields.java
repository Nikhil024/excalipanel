// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A dashboard as it's to be. */
public final class DashboardFields extends Thing {
    public Dashboard dashboard() {
        return read("dashboard", Dashboard.class);
    }

    public DashboardFields dashboard(Dashboard value) {
        put("dashboard", value);
        return this;
    }

    /** What `updated` said when it was looked at. It's refused if somebody changed it since. Left out for a new one. */
    public Long seen() {
        return read("seen", Long.class);
    }

    public DashboardFields seen(Long value) {
        put("seen", value);
        return this;
    }
}
