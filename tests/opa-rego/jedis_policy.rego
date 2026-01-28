package jedis_policy

# Default deny all access
default allow = false

# Define roles for Star Wars characters
jedi_masters = {"Yoda", "Mace Windu", "Obi-Wan Kenobi"}
jedi_knights = {"Anakin Skywalker", "Kit Fisto", "Plo Koon"}
sith_lords = {"Darth Sidious", "Darth Vader", "Darth Maul"}

# Rule to allow Jedi Masters to perform any task on any planet
allow if {
    input.subject.id == jedi_masters[_]
    input.action == "execute"
}

# Rule to allow Obi-Wan to color his own lightsaber on Tatooine
allow if {
    input.subject.id == "Obi-Wan Kenobi"
    input.action == "execute"
    input.object.task == "color-obi-wan-lightsaber"
    input.object.location == "tatooine"
}

# Rule to allow only Darth Sidious to promote Anakin to master on Moraband
allow if {
    input.subject.id == "Darth Sidious"
    input.action == "execute"
    input.object.task == "promote-anakin-to-master"
    input.object.location == "moraband"
}

# Rule to allow Jedi Knights to view but not modify the workflow
allow if {
    input.subject.id == jedi_knights[_]
    input.action == "view"
}

# Rule to allow Sith Lords to view and execute the workflow
allow if {
    input.subject.id == sith_lords[_]
    input.action == "view"
}
