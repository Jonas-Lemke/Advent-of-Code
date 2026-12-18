import re

class FancyMicrowave:
    def __init__(self):
        self.display_value = "0" 

    # get operation for the press button and execute it 
    def press_button(self, button):
        match button:
            case _ if re.fullmatch(r"\[[0-9]+\]", button):
                a = re.fullmatch(r"\[([0-9]+)\]", button).group(1)
                self.append(a)
            case _ if re.fullmatch(r"\[\*[0-9]+\]", button):
                a = re.fullmatch(r"\[\*([0-9]+)\]", button).group(1)
                self.multiply(a)
            case _ if re.fullmatch(r"\[\/[0-9]+\]", button):
                a = re.fullmatch(r"\[\/([0-9]+)\]", button).group(1)
                self.divide(a)
            case _ if re.fullmatch(r"\[[0-9]+->[0-9]+\]", button):
                a = re.fullmatch(r"\[([0-9]+)->[0-9]+\]", button).group(1)
                b = re.fullmatch(r"\[[0-9]+->([0-9]+)\]", button).group(1)
                self.replace_instances(a, b)
            case _ if re.fullmatch(r"\[oct\]", button):
                self.octal_representation()
            case _ if re.fullmatch(r"\[bksp\]", button):
                self.remove_rightmost_digit()
            case _:
                print("could not match input")

    def append(self, a):
        if self.display_value != "0":
            self.display_value = self.display_value + a
        else:        
            self.display_value = a
       
    def multiply(self, a):
        self.display_value = str(int(self.display_value) * int(a))
        
    def divide(self, a):
        self.display_value = str(int(int(self.display_value) / int(a)))

    def replace_instances(self, a, b):
        self.display_value = self.display_value.replace(a, b)
        
    def octal_representation(self):
        self.display_value = format(int(self.display_value), "o")

    def remove_rightmost_digit(self):
        if len(self.display_value) > 1:
            self.display_value = self.display_value[:-1]
        else:
            self.display_value = "0"
 

puzzle_input = ["[*8]", "[oct]", "[0->9]", "[*7]", "[/2]", "[1->9]", "[bksp]", "[3]", "[2]"] 

# get reached numbers for all combinations of one to three button presses
number_by_buttons = {(): 0}

for first_button in puzzle_input:
    microwave = FancyMicrowave()
    microwave.press_button(first_button)
    number_by_buttons[(first_button,)] = int(microwave.display_value)
    for second_button in puzzle_input:
        microwave = FancyMicrowave()
        microwave.press_button(first_button)
        microwave.press_button(second_button)
        number_by_buttons[(first_button, second_button)] = int(microwave.display_value)
        for third_button in puzzle_input:
            microwave = FancyMicrowave()
            microwave.press_button(first_button)
            microwave.press_button(second_button)
            microwave.press_button(third_button)
            number_by_buttons[(first_button, second_button, third_button)] = int(microwave.display_value)

# calculate sum of all distinct reached numbers
total = 0
for val in list(set(number_by_buttons.values())):
    total += val
print(total)

